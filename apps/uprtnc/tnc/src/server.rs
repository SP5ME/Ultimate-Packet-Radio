// SPDX-License-Identifier: GPL-3.0-only
use crate::{audio, hdlc, modem, ptt};
use std::{
    collections::VecDeque,
    env,
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use upr_engine::kiss::{Command, Decoder, Direction, Packet};

struct Settings {
    profile: modem::Profile,
    input: u32,
    output: u32,
    port: u16,
    channel: u8,
    transmit: bool,
    ptt: Option<(u16, String)>,
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

impl Settings {
    fn read() -> io::Result<Self> {
        let args: Vec<_> = env::args().skip(1).collect();
        let [mode, input, output, port, channel, transmit, ptt_line, com] = args.as_slice() else {
            return Err(invalid(
                "expected modem, input, output, TCP port, KISS channel, TX, PTT line and COM port",
            ));
        };
        let device = |name: &str| {
            if name == "default" {
                Ok(u32::MAX)
            } else {
                name.parse()
                    .map_err(|_| invalid("invalid WinMM device index"))
            }
        };
        let transmit = match transmit.as_str() {
            "1" => true,
            "0" => false,
            _ => return Err(invalid("invalid TX flag")),
        };
        let ptt = if transmit && ptt_line != "-" {
            let port = com
                .strip_prefix("COM")
                .and_then(|value| value.parse::<u16>().ok())
                .filter(|&value| value > 0 && value <= 999)
                .ok_or_else(|| invalid("invalid COM port"))?;
            Some((port, ptt_line.to_owned()))
        } else {
            None
        };
        Ok(Self {
            profile: modem::Profile::named(mode).ok_or_else(|| invalid("invalid modem"))?,
            input: device(input)?,
            output: device(output)?,
            port: port
                .parse()
                .ok()
                .filter(|&value| value >= 1024)
                .ok_or_else(|| invalid("invalid TCP port"))?,
            channel: channel
                .parse()
                .ok()
                .filter(|&value| value < 16)
                .ok_or_else(|| invalid("invalid KISS port"))?,
            transmit,
            ptt,
        })
    }
}

struct Client {
    socket: TcpStream,
    decoder: Decoder,
    invalid_escape: bool,
    incoming: VecDeque<Vec<u8>>,
    outgoing: VecDeque<u8>,
    tx_delay: usize,
}

impl Client {
    fn new(socket: TcpStream) -> io::Result<Self> {
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            decoder: Decoder::with_limit(Direction::ToTnc, hdlc::MAX_FRAME + 1),
            invalid_escape: false,
            incoming: VecDeque::new(),
            outgoing: VecDeque::new(),
            tx_delay: 30,
        })
    }

    fn poll(&mut self, settings: &Settings) -> io::Result<()> {
        let mut bytes = [0; 2048];
        match self.socket.read(&mut bytes) {
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(count) => {
                for &byte in &bytes[..count] {
                    self.decoder.feed(&[byte], |event| match event {
                        Ok(packet) if !self.invalid_escape && packet.port == settings.channel => {
                            match packet.command {
                                Command::Data(data)
                                    if settings.transmit
                                        && self.incoming.len() < 4
                                        && (hdlc::MIN_FRAME..=hdlc::MAX_FRAME)
                                            .contains(&data.len()) =>
                                {
                                    self.incoming.push_back(data);
                                }
                                Command::TxDelay(delay) => {
                                    self.tx_delay = usize::from(delay).clamp(12, 100)
                                }
                                _ => {}
                            }
                        }
                        Err(_) => self.invalid_escape = true,
                        _ => {}
                    });
                    if byte == 0xc0 {
                        self.invalid_escape = false;
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(error),
        }
        if !self.outgoing.is_empty() {
            match self.socket.write(self.outgoing.as_slices().0) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(count) => {
                    self.outgoing.drain(..count);
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn receive(&mut self, port: u8, frame: Vec<u8>) {
        if let Ok(wire) = (Packet {
            port,
            command: Command::Data(frame),
        })
        .encode(Direction::ToHost)
        {
            if self.outgoing.len() + wire.len() <= 8192 {
                self.outgoing.extend(wire);
            }
        }
    }
}

pub fn run() -> io::Result<()> {
    let settings = Settings::read()?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, settings.port))?;
    listener.set_nonblocking(true)?;
    let mut capture = audio::Capture::open(settings.input)?;
    let ptt = settings
        .ptt
        .as_ref()
        .map(|(port, line)| ptt::Ptt::open(*port, line))
        .transpose()?;
    let mut output = settings
        .transmit
        .then(|| audio::Output::open(settings.output))
        .transpose()?;
    let stop = Arc::new(AtomicBool::new(false));
    let reader = Arc::clone(&stop);
    thread::spawn(move || {
        let _ = io::copy(&mut io::stdin().lock(), &mut io::sink());
        reader.store(true, Ordering::Relaxed);
    });

    let mut client = None::<Client>;
    let mut dsp = modem::Receiver::new(settings.profile);
    let mut decoder = hdlc::Receiver::default();
    let mut clear_since = Instant::now();
    let mut playback_deadline = None;
    println!(
        "UPRtnc ready: KISS 127.0.0.1:{} / {} ({})",
        settings.port,
        settings.channel,
        if settings.transmit { "RX/TX" } else { "RX" }
    );
    io::stdout().flush()?;
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((socket, _)) if client.is_none() => client = Some(Client::new(socket)?),
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(error),
        }
        if client
            .as_mut()
            .is_some_and(|peer| peer.poll(&settings).is_err())
        {
            client = None;
        }
        capture.drain(|samples| {
            if playback_deadline.is_some() {
                return;
            }
            let mut active = false;
            for &sample in samples {
                let had_carrier = dsp.carrier();
                if let Some(frame) = dsp.sample(sample).and_then(|symbol| decoder.symbol(symbol)) {
                    if let Some(peer) = client.as_mut() {
                        peer.receive(settings.channel, frame);
                    }
                }
                if dsp.carrier() {
                    active = true;
                } else if had_carrier {
                    decoder = hdlc::Receiver::default();
                }
            }
            if active {
                clear_since = Instant::now();
            }
        })?;

        if let Some(player) = output.as_mut() {
            if let Some(deadline) = playback_deadline {
                if player.completed()? || client.is_none() {
                    player.cancel()?;
                    if let Some(ptt) = &ptt {
                        ptt.set(false)?;
                    }
                    playback_deadline = None;
                    dsp = modem::Receiver::new(settings.profile);
                    decoder = hdlc::Receiver::default();
                    clear_since = Instant::now();
                } else if Instant::now() >= deadline {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "audio playback stalled",
                    ));
                }
            } else if clear_since.elapsed() >= Duration::from_millis(100) {
                if let Some((frame, delay)) = client.as_mut().and_then(|peer| {
                    peer.incoming
                        .pop_front()
                        .map(|frame| (frame, peer.tx_delay))
                }) {
                    let flags = (delay * settings.profile.baud).div_ceil(800);
                    let pcm = modem::render(&hdlc::encode(&frame, flags), settings.profile);
                    let duration = Duration::from_secs_f64(pcm.len() as f64 / modem::RATE as f64);
                    if let Some(ptt) = &ptt {
                        ptt.set(true)?;
                        thread::sleep(Duration::from_millis(40));
                    }
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    player.play(pcm)?;
                    playback_deadline = Some(Instant::now() + duration + Duration::from_secs(2));
                }
            }
        }
        thread::sleep(Duration::from_millis(4));
    }
    // Drop order on exit is output (cancel audio), then PTT (release).
    Ok(())
}
