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

mod ble;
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

struct Connection {
    stream: Device,
    decoder: Decoder,
    queue: VecDeque<Vec<u8>>,
    offset: usize,
    bytes: usize,
}
impl Connection {
    fn new(stream: Device) -> Self {
        Self {
            stream,
            decoder: Decoder::with_limit(Direction::ToHost, MAX_KISS),
            queue: VecDeque::new(),
            offset: 0,
            bytes: 0,
        }
    }
    fn enqueue(&mut self, packet: Packet) -> io::Result<()> {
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
                if let Err(e) = self.adapters[i].io.as_mut().unwrap().enqueue(packet) {
                    self.lost(i, e.kind(), out);
                    continue;
                }
            }
            out.push(Notice::Link(event))
        }
    }
    pub fn command(
        &mut self,
        op: impl FnOnce(&mut Engine) -> Result<Vec<Event>, upr_engine::link::Error>,
    ) -> Result<Vec<Notice>, upr_engine::link::Error> {
        let events = op(&mut self.engine)?;
        let mut out = vec![];
        self.dispatch(events, &mut out);
        Ok(out)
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
        let mut buffer = [0; 4096];
        for _ in 0..4 {
            let Some(io) = self.adapters[i].io.as_mut() else {
                return Ok(());
            };
            io.flush()?;
            let n = match io.stream.read(&mut buffer) {
                Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
                Ok(n) => n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            };
            let mut frames = vec![];
            io.decoder.feed(&buffer[..n], |event| frames.push(event));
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
        let mut out = self.command(|e| e.tick(now))?;
        self.now = now;
        for i in 0..self.adapters.len() {
            if let Err(e) = self.pump(i, &mut out) {
                self.lost(i, e.kind(), &mut out)
            }
        }
        Ok(out)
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
    fn short_writes_preserve_escape_and_frame_order() {
        let device = Slow::default();
        let output = device.output.clone();
        let mut c = Connection::new(Box::new(device));
        c.enqueue(packet(vec![0xc0])).unwrap();
        c.enqueue(packet(vec![1])).unwrap();
        for left in (0..9).rev() {
            c.flush().unwrap();
            assert_eq!(c.bytes, left);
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
}
