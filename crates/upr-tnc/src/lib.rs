// SPDX-License-Identifier: GPL-3.0-only
//! Shared KISS device lifecycle and bounded I/O, adapted from SP5ME Station
//! and Terminal src/transport.rs. 2026 changes: injected streams, generations
//! scoped to physical interfaces, callback KISS decoder, no tail copies.
use std::{
    collections::VecDeque,
    io::{self, ErrorKind, Read, Write},
    net::{TcpStream, ToSocketAddrs},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::{Duration, Instant},
};
use upr_engine::{
    ax25::Address,
    kiss::{self, Command, Decoder, Direction, Packet},
    link::{Config, Engine, Event, Generation, Interface, Port, Route},
};

pub mod ble;
mod serial;
pub mod services;
pub trait Stream: Read + Write + Send {}
impl<T: Read + Write + Send> Stream for T {}
type Device = Box<dyn Stream>;
const MAX_TX: usize = 65536;
const MAX_KISS: usize = 8301;

#[derive(Clone, Debug)]
pub enum Endpoint {
    Tcp(String),
    Serial(String, u32),
    Ble(String),
}
impl Endpoint {
    fn open(&self) -> io::Result<Device> {
        match self {
            Self::Serial(device, baud) => serial::open(device, *baud),
            Self::Ble(profile) => ble::open(profile),
            Self::Tcp(endpoint) => {
                let addresses = endpoint.to_socket_addrs()?;
                let deadline = Instant::now() + Duration::from_secs(1);
                let mut error = io::Error::new(ErrorKind::InvalidInput, "No TNC address");
                for address in addresses {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        break;
                    }
                    match TcpStream::connect_timeout(&address, remaining) {
                        Ok(socket) => {
                            socket.set_nonblocking(true)?;
                            socket.set_nodelay(true)?;
                            return Ok(Box::new(socket));
                        }
                        Err(e) => error = e,
                    }
                }
                Err(error)
            }
        }
    }
}

#[derive(Debug)]
pub enum Notice {
    Online(Interface, Generation),
    Lost(Interface, ErrorKind),
    Invalid(Interface, kiss::Error),
    Rx(Route, Vec<u8>),
    Link(Event),
}

/// One physical connection. Drop on any I/O failure to discard partial KISS
/// input, incomplete writes and queued transmissions together.
pub struct Connection {
    stream: Device,
    decoder: Decoder,
    queue: VecDeque<Vec<u8>>,
    offset: usize,
    bytes: usize,
    written: u64,
}
impl Connection {
    fn new(stream: Device) -> Self {
        Self {
            stream,
            decoder: Decoder::with_limit(Direction::ToHost, MAX_KISS),
            queue: VecDeque::new(),
            offset: 0,
            bytes: 0,
            written: 0,
        }
    }
    /// Accepted KISS client. Keep its decoder and bounded queue independent.
    pub fn from_client(socket: TcpStream) -> io::Result<Self> {
        socket.set_nonblocking(true)?;
        socket.set_nodelay(true)?;
        let mut client = Self::new(Box::new(socket));
        client.decoder = Decoder::with_limit(Direction::ToTnc, MAX_KISS);
        Ok(client)
    }
    /// May block on device setup. Call from the connector worker.
    pub fn open(endpoint: &Endpoint) -> io::Result<Self> {
        endpoint.open().map(Self::new)
    }
    pub fn queued_frames(&self) -> usize {
        self.queue.len()
    }
    /// Entire KISS records accepted by the OS stream (or BLE bridge).
    /// Neither physical transmission nor an AX.25 acknowledgment.
    pub fn written_frames(&self) -> u64 {
        self.written
    }
    /// Sequence of the last accepted record, including partially written records.
    pub fn last_record(&self) -> u64 {
        self.written_frames()
            .saturating_add(self.queued_frames() as u64)
    }
    pub fn enqueue(&mut self, packet: Packet) -> io::Result<()> {
        if matches!(&packet.command, Command::Data(data) if data.len() >= MAX_KISS) {
            return Err(ErrorKind::InvalidInput.into());
        }
        let wire = packet
            .encode(Direction::ToTnc)
            .map_err(|_| ErrorKind::InvalidInput)?;
        if wire.len() > MAX_TX - self.bytes || self.queue.len() >= 512 {
            return Err(ErrorKind::OutOfMemory.into());
        }
        self.bytes += wire.len();
        self.queue.push_back(wire);
        Ok(())
    }
    /// Bounded work per pass, shared by Manager and the operator runtime.
    /// Returns false when no more bytes are ready. Errors are terminal.
    pub fn poll_chunk(
        &mut self,
        receive: impl FnMut(Result<Packet, kiss::Error>),
    ) -> io::Result<bool> {
        self.flush()?;
        let mut buffer = [0; 4096];
        let n = match self.stream.read(&mut buffer) {
            Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
            Ok(n) => n,
            Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(false),
            Err(e) if e.kind() == ErrorKind::Interrupted => return Ok(true),
            Err(e) => return Err(e),
        };
        self.decoder.feed(&buffer[..n], receive);
        Ok(true)
    }
    fn flush(&mut self) -> io::Result<()> {
        for _ in 0..64 {
            let Some(front) = self.queue.front() else {
                break;
            };
            match self.stream.write(&front[self.offset..]) {
                Ok(0) => return Err(ErrorKind::WriteZero.into()),
                Ok(n) => {
                    self.bytes -= n;
                    self.offset += n;
                    if self.offset == front.len() {
                        self.queue.pop_front();
                        self.written = self.written.saturating_add(1);
                        self.offset = 0;
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}
struct Adapter {
    id: Interface,
    ports: Vec<Port>,
    endpoint: Endpoint,
    config: Config,
    generation: Generation,
    retry: u64,
    pending: Option<Receiver<io::Result<Device>>>,
    io: Option<Connection>,
}
impl Adapter {
    fn route(&self, port: Port) -> Route {
        Route {
            interface: self.id,
            port,
            generation: self.generation,
        }
    }
    fn dial(&mut self, now: u64) -> io::Result<Option<Device>> {
        if let Some(rx) = &self.pending {
            let result = match rx.try_recv() {
                Err(TryRecvError::Empty) => return Ok(None),
                Err(TryRecvError::Disconnected) => Err(io::Error::other("dial worker")),
                Ok(value) => value,
            };
            self.pending = None;
            return result.map(Some);
        }
        if now >= self.retry {
            let (send, recv) = mpsc::sync_channel(1);
            let endpoint = self.endpoint.clone();
            thread::Builder::new()
                .name("kiss-transport-connect".into())
                .spawn(move || {
                    let _ = send.send(endpoint.open());
                })?;
            self.pending = Some(recv);
        }
        Ok(None)
    }
}

/// All engine commands and callbacks run on the caller's thread. Only device
/// opening can block and runs on a worker. Never replay a previous TX queue.
pub struct Manager {
    engine: Engine,
    adapters: Vec<Adapter>,
    now: u64,
}
impl Manager {
    pub fn new(local: Address) -> Self {
        Self {
            engine: Engine::new(local),
            adapters: vec![],
            now: 0,
        }
    }
    pub fn add(
        &mut self,
        id: Interface,
        endpoint: Endpoint,
        ports: &[Port],
        config: Config,
    ) -> io::Result<()> {
        if ports.is_empty()
            || self.adapters.iter().any(|a| a.id == id)
            || self.adapters.iter().map(|a| a.ports.len()).sum::<usize>() + ports.len() > 32
            || ports
                .iter()
                .enumerate()
                .any(|(i, p)| p.0 > 15 || ports[..i].contains(p))
        {
            return Err(ErrorKind::InvalidInput.into());
        }
        self.adapters.push(Adapter {
            id,
            ports: ports.to_vec(),
            endpoint,
            config,
            generation: Generation(0),
            retry: 0,
            pending: None,
            io: None,
        });
        Ok(())
    }
    pub fn engine(&self) -> &Engine {
        &self.engine
    }
    pub fn route(&self, id: Interface, port: Port) -> Option<Route> {
        self.adapters
            .iter()
            .find(|a| a.id == id && a.ports.contains(&port) && a.io.is_some())
            .map(|a| a.route(port))
    }
    fn lost(&mut self, i: usize, why: ErrorKind, out: &mut Vec<Notice>) {
        let a = &mut self.adapters[i];
        if a.io.take().is_some() {
            for &p in &a.ports {
                if let Ok(events) = self.engine.detach(a.route(p)) {
                    out.extend(events.into_iter().map(Notice::Link))
                }
            }
        }
        a.retry = self.now.saturating_add(1000);
        out.push(Notice::Lost(a.id, why));
    }
    fn dispatch(&mut self, events: Vec<Event>, out: &mut Vec<Notice>) {
        for event in events {
            if let Event::Tx(route, data) = &event {
                let Some(i) = self.adapters.iter().position(|a| {
                    a.route(route.port) == *route && a.ports.contains(&route.port) && a.io.is_some()
                }) else {
                    continue;
                };
                let packet = Packet {
                    port: route.port.0,
                    command: Command::Data(data.clone()),
                };
                let io = self.adapters[i].io.as_mut().unwrap();
                if let Err(e) = io.enqueue(packet) {
                    self.lost(i, e.kind(), out);
                    continue;
                }
                self.engine.queued(*route, data, io.last_record());
            }
            out.push(Notice::Link(event))
        }
    }
    // A later failure in the same batch can invalidate a previously accepted
    // session, e.g. filling the TX queue with UA, or EOF just after SABM.
    fn finish(&self, mut out: Vec<Notice>) -> Vec<Notice> {
        out.retain(|notice| match notice {
            Notice::Link(Event::Connected(id)) => self.engine.snapshot(*id).is_some(),
            _ => true,
        });
        out
    }
    pub fn command(
        &mut self,
        op: impl FnOnce(&mut Engine) -> Result<Vec<Event>, upr_engine::link::Error>,
    ) -> Result<Vec<Notice>, upr_engine::link::Error> {
        let events = op(&mut self.engine)?;
        let mut out = vec![];
        self.dispatch(events, &mut out);
        Ok(self.finish(out))
    }
    fn start(&mut self, i: usize, stream: Device, out: &mut Vec<Notice>) -> io::Result<()> {
        let a = &mut self.adapters[i];
        a.generation = Generation(
            a.generation
                .0
                .checked_add(1)
                .ok_or(ErrorKind::InvalidInput)?,
        );
        for (n, &p) in a.ports.iter().enumerate() {
            if self.engine.attach(a.route(p), a.config).is_err() {
                for &previous in &a.ports[..n] {
                    let _ = self.engine.detach(a.route(previous));
                }
                return Err(ErrorKind::InvalidInput.into());
            }
        }
        a.io = Some(Connection::new(stream));
        out.push(Notice::Online(a.id, a.generation));
        Ok(())
    }
    fn pump(&mut self, i: usize, out: &mut Vec<Notice>) -> io::Result<()> {
        if self.adapters[i].io.is_none() {
            if let Some(stream) = self.adapters[i].dial(self.now)? {
                self.start(i, stream, out)?
            } else {
                return Ok(());
            }
        }
        for _ in 0..4 {
            let Some(io) = self.adapters[i].io.as_mut() else {
                return Ok(());
            };
            let mut frames = vec![];
            let before = io.written_frames();
            let received = io.poll_chunk(|event| frames.push(event))?;
            let through = io.written_frames();
            if before != through {
                let a = &self.adapters[i];
                for &port in &a.ports {
                    self.engine.written(a.route(port), through);
                }
            }
            if !received {
                break;
            }
            for event in frames {
                let a = &self.adapters[i];
                if a.io.is_none() {
                    return Ok(());
                }
                match event {
                    Ok(Packet {
                        port,
                        command: Command::Data(bytes),
                    }) if a.ports.contains(&Port(port)) => {
                        let route = a.route(Port(port));
                        let events = self
                            .engine
                            .receive(route, &bytes)
                            .unwrap_or_else(|error| vec![Event::Fault(route, None, error)]);
                        out.push(Notice::Rx(route, bytes));
                        self.dispatch(events, out)
                    }
                    Err(e) => out.push(Notice::Invalid(a.id, e)),
                    _ => {}
                }
            }
        }
        Ok(())
    }
    pub fn poll(&mut self, now: u64) -> Result<Vec<Notice>, upr_engine::link::Error> {
        // Consume replies already readable at the deadline before expiring T1.
        self.engine.set_time(now)?;
        self.now = now;
        let mut out = vec![];
        for i in 0..self.adapters.len() {
            if let Err(e) = self.pump(i, &mut out) {
                self.lost(i, e.kind(), &mut out)
            }
        }
        let events = self.engine.tick(now)?;
        self.dispatch(events, &mut out);
        Ok(self.finish(out))
    }
}

#[cfg(test)]
mod queue_tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct Slow {
        output: Arc<Mutex<Vec<u8>>>,
        blocked: bool,
    }
    impl Read for Slow {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(ErrorKind::WouldBlock.into())
        }
    }
    impl Write for Slow {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            self.blocked = !self.blocked;
            if !self.blocked {
                return Err(ErrorKind::WouldBlock.into());
            }
            self.output.lock().unwrap().push(data[0]);
            Ok(1)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    fn packet(bytes: Vec<u8>) -> Packet {
        Packet {
            port: 0,
            command: Command::Data(bytes),
        }
    }
    #[test]
    fn partial_kiss_writes_do_not_spend_ax25_retries() {
        let mut m = Manager::new(Address::new("A", 0).unwrap());
        m.add(
            Interface(0),
            Endpoint::Tcp("unused".into()),
            &[Port(0)],
            Config::default(),
        )
        .unwrap();
        m.start(0, Box::<Slow>::default(), &mut vec![]).unwrap();
        let route = m.route(Interface(0), Port(0)).unwrap();
        m.command(|e| e.connect(route, Address::new("B", 0).unwrap()))
            .unwrap();
        let mut now = 0;
        while m.adapters[0].io.as_ref().unwrap().written_frames() == 0 {
            now += 6000;
            assert!(now < 150000);
            assert!(m.poll(now).unwrap().is_empty());
        }
        assert!(m.poll(now + 4999).unwrap().is_empty());
        assert!(
            matches!(m.poll(now+5000).unwrap().as_slice(),[Notice::Link(Event::Tx(_,bytes))] if bytes[14]==0x3f)
        );
    }

    #[test]
    fn short_writes_preserve_escape_and_frame_order() {
        let device = Slow::default();
        let output = device.output.clone();
        let mut c = Connection::new(Box::new(device));
        c.enqueue(packet(vec![0xc0])).unwrap();
        c.enqueue(packet(vec![1])).unwrap();
        for left in (0..9).rev() {
            c.flush().unwrap();
            assert_eq!(c.bytes, left);
            let written = u64::from(left <= 4) + u64::from(left == 0);
            assert_eq!(c.written_frames(), written);
            assert_eq!(c.queued_frames(), 2 - written as usize);
        }
        assert!(c.queue.is_empty());
        assert_eq!(
            *output.lock().unwrap(),
            [0xc0, 0, 0xdb, 0xdc, 0xc0, 0xc0, 0, 1, 0xc0]
        );
    }

    #[test]
    fn bound_frames_and_encoded_bytes_independently() {
        for (size, count) in [(1, 512), (1024, MAX_TX / 2051)] {
            let mut c = Connection::new(Box::<Slow>::default());
            for _ in 0..count {
                c.enqueue(packet(vec![0xdb; size])).unwrap();
            }
            assert_eq!(
                c.enqueue(packet(vec![0xdb; size])).unwrap_err().kind(),
                ErrorKind::OutOfMemory
            );
            assert_eq!(c.bytes, count * (size * 2 + 3));
            assert_eq!(c.queue.len(), count);
        }
    }

    #[test]
    fn eof_after_sabm_suppresses_connected_without_affecting_other_routes() {
        let mut manager = Manager::new(Address::new("LOCAL", 0).unwrap());
        for id in [1, 2] {
            manager
                .add(
                    Interface(id),
                    Endpoint::Tcp("unused".into()),
                    &[Port(12)],
                    Config::default(),
                )
                .unwrap();
        }
        let sabm = [
            192, 219, 220, 152, 158, 134, 130, 152, 64, 224, 164, 138, 154, 158, 168, 138, 97, 63,
            192,
        ];
        struct DropAfterSabm(io::Cursor<Vec<u8>>);
        impl Read for DropAfterSabm {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.0.read(buf)
            }
        }
        impl Write for DropAfterSabm {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                Ok(bytes.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let mut notices = vec![];
        manager
            .start(
                0,
                Box::new(DropAfterSabm(io::Cursor::new(sabm.to_vec()))),
                &mut notices,
            )
            .unwrap();
        manager
            .start(1, Box::<Slow>::default(), &mut notices)
            .unwrap();
        let other = manager.route(Interface(2), Port(12)).unwrap();
        let notices = manager.poll(25).unwrap();
        assert!(
            notices
                .iter()
                .any(|e| matches!(e, Notice::Lost(Interface(1), ErrorKind::UnexpectedEof)))
        );
        assert!(
            !notices
                .iter()
                .any(|e| matches!(e, Notice::Link(Event::Connected(_))))
        );
        assert!(
            notices
                .iter()
                .any(|e| matches!(e, Notice::Link(Event::Closed(_))))
        );
        assert_eq!(manager.route(Interface(2), Port(12)), Some(other));
        assert_eq!(manager.adapters[0].retry, 1025);
    }

    #[test]
    fn tcp_ua_waiting_at_t1_prevents_retry() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (mut peer, _) = listener.accept().unwrap();
        client.set_nonblocking(true).unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let probe = client.try_clone().unwrap();
        let mut manager = Manager::new(Address::new("LOCAL", 0).unwrap());
        manager
            .add(
                Interface(1),
                Endpoint::Tcp("unused".into()),
                &[Port(0)],
                Config::default(),
            )
            .unwrap();
        manager.start(0, Box::new(client), &mut vec![]).unwrap();
        let route = manager.route(Interface(1), Port(0)).unwrap();
        let remote = Address::new("REMOTE", 0).unwrap();
        manager.command(|e| e.connect(route, remote)).unwrap();
        manager.poll(0).unwrap();
        let mut request = [0; 18];
        peer.read_exact(&mut request).unwrap();
        assert_eq!(request[16], 63);
        let reply = [
            192, 0, 152, 158, 134, 130, 152, 64, 96, 164, 138, 154, 158, 168, 138, 225, 115, 192,
        ];
        peer.write_all(&reply).unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            match probe.peek(&mut request) {
                Ok(18) => break,
                Ok(_) => (),
                Err(e) if e.kind() == ErrorKind::WouldBlock => (),
                Err(e) => panic!("{e}"),
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(1));
        }
        let notices = manager.poll(5000).unwrap();
        assert!(
            notices
                .iter()
                .any(|e| matches!(e, Notice::Link(Event::Connected(_))))
        );
        assert!(
            !notices
                .iter()
                .any(|e| matches!(e, Notice::Link(Event::Tx(..))))
        );
    }
}
