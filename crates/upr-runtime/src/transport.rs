// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 UltimatePR Station contributors.
// Adapted from Station and Terminal src/transport.rs. Shared KISS streams
// own both framing directions, the bounded TX queue and all device handles.
use crate::config::TransportKind;
use std::{
    io,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};
use upr_engine::kiss::{Command, Packet};
use upr_tnc::{Connection, Endpoint};

/// At most one background dial (including DNS). BLE retries alternate direct and scanned connections on Windows.
/// Generation tags prevent a completed dial from restoring an obsolete configuration.
#[derive(Default)]
pub struct Connector {
    pending: Option<(u64, Receiver<io::Result<Transport>>)>,
    generation: u64,
    next_ms: u64,
    ble_failures: u32,
}
impl Connector {
    pub fn reset(&mut self, next_ms: u64) {
        self.generation = self.generation.wrapping_add(1);
        self.next_ms = next_ms;
        self.ble_failures = 0;
    }
    pub fn ble_retry(&self, now: u64) -> (u32, u64) {
        (self.ble_failures, self.next_ms.saturating_sub(now) / 1000)
    }
    pub fn retry(&mut self, now: u64) {
        self.next_ms = now;
    }
    pub fn poll(
        &mut self,
        endpoint: &str,
        kind: TransportKind,
        baud: u32,
        now: u64,
    ) -> Option<io::Result<Transport>> {
        if let Some((generation, receiver)) = &self.pending {
            let result = match receiver.try_recv() {
                Ok(result) => result,
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => {
                    Err(io::Error::other("TNC connection worker stopped"))
                }
            };
            let current = *generation == self.generation;
            self.pending = None;
            if current {
                let delay = if result.is_err() && matches!(kind, TransportKind::Ble) {
                    let delay = (1000_u64 << self.ble_failures.min(5)).min(30_000);
                    self.ble_failures = self.ble_failures.saturating_add(1);
                    delay
                } else {
                    self.ble_failures = 0;
                    1000
                };
                self.next_ms = now.saturating_add(delay);
                return Some(result);
            }
            // An obsolete socket is dropped here, never exposed to the caller.
        }
        if now >= self.next_ms {
            let (sender, receiver) = mpsc::sync_channel(1);
            let endpoint = endpoint.to_owned();
            let rescan = cfg!(windows) && self.ble_failures % 2 == 1;
            match thread::Builder::new()
                .name("kiss-transport-connect".into())
                .spawn(move || {
                    let result = match kind {
                        TransportKind::Tcp => Transport::connect(&endpoint),
                        TransportKind::Ble if rescan => {
                            upr_tnc::ble::rescan(&endpoint).map(|connection| Transport {
                                connection,
                                invalid: 0,
                            })
                        }
                        TransportKind::Ble => Transport::connect_ble(&endpoint),
                        TransportKind::Serial => Transport::connect_serial(&endpoint, baud),
                    };
                    let _ = sender.send(result);
                }) {
                Ok(_) => self.pending = Some((self.generation, receiver)),
                Err(e) => {
                    self.next_ms = now.saturating_add(1000);
                    return Some(Err(e));
                }
            }
        }
        None
    }
}

pub struct Transport {
    connection: Connection,
    invalid: u64,
}

impl Transport {
    fn open(endpoint: Endpoint) -> io::Result<Self> {
        Ok(Self {
            connection: Connection::open(&endpoint)?,
            invalid: 0,
        })
    }

    pub fn connect(endpoint: &str) -> io::Result<Self> {
        Self::open(Endpoint::Tcp(endpoint.into()))
    }

    pub fn connect_serial(device: &str, baud: u32) -> io::Result<Self> {
        Self::open(Endpoint::Serial(device.into(), baud))
    }

    pub fn connect_ble(profile: &str) -> io::Result<Self> {
        if !upr_tnc::ble::valid_endpoint(profile) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Self::open(Endpoint::Ble(profile.into()))
    }

    #[cfg(windows)]
    pub fn available_serial_ports() -> io::Result<Vec<String>> {
        use windows_sys::Win32::Storage::FileSystem::QueryDosDeviceW;
        let mut ports = Vec::new();
        for number in 1..=256 {
            let name = format!("COM{number}");
            let wide = name.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
            let mut target = [0u16; 512];
            // SAFETY: name is NUL-terminated and target is a writable output buffer.
            let result =
                unsafe { QueryDosDeviceW(wide.as_ptr(), target.as_mut_ptr(), target.len() as u32) };
            if result > 0 {
                ports.push(name);
            }
        }
        Ok(ports)
    }

    #[cfg(unix)]
    pub fn available_serial_ports() -> io::Result<Vec<String>> {
        use std::os::unix::fs::FileTypeExt;
        let mut ports = vec![];
        for entry in std::fs::read_dir("/dev")? {
            let entry = entry?;
            let name = entry.file_name();
            if [
                "ttyUSB", "ttyACM", "ttyS", "ttyAMA", "rfcomm", "cu.", "tty.",
            ]
            .iter()
            .any(|prefix| name.as_encoded_bytes().starts_with(prefix.as_bytes()))
                && entry.file_type()?.is_char_device()
                && let Ok(path) = entry.path().into_os_string().into_string()
            {
                ports.push(path);
            }
        }
        ports.sort();
        Ok(ports)
    }

    pub fn queued_frames(&self) -> usize {
        self.connection.queued_frames()
    }

    pub(crate) fn last_record(&self) -> u64 {
        self.connection.last_record()
    }
    pub fn written_frames(&self) -> u64 {
        self.connection.written_frames()
    }

    pub fn invalid_frames(&self) -> u64 {
        self.invalid
    }

    /// Enqueue only. The stream may still be blocked at this point.
    pub fn send(&mut self, port: u8, frame: &[u8]) -> io::Result<()> {
        self.connection.enqueue(Packet {
            port,
            command: Command::Data(frame.to_vec()),
        })
    }

    pub fn poll(&mut self) -> io::Result<Vec<(u8, Vec<u8>)>> {
        let mut frames = vec![];
        self.poll_into(&mut frames)?;
        Ok(frames)
    }
    pub(crate) fn poll_into(&mut self, frames: &mut Vec<(u8, Vec<u8>)>) -> io::Result<()> {
        // Cap work per interface and timer cycle. If a stream dies during
        // this batch, discard the entire batch before link processing.
        for _ in 0..4 {
            if !self.connection.poll_chunk(|event| match event {
                Ok(Packet {
                    port,
                    command: Command::Data(data),
                }) => frames.push((port << 4, data)),
                Err(_) => self.invalid = self.invalid.saturating_add(1),
                _ => {}
            })? {
                break;
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ble_backoff_is_bounded_and_manual_reset_is_immediate() {
        let mut connector = Connector::default();
        for (index, seconds) in [1, 2, 4, 8, 16, 30, 30].into_iter().enumerate() {
            let (tx, rx) = mpsc::sync_channel(1);
            connector.pending = Some((0, rx));
            tx.send(Err(io::Error::other("offline"))).unwrap();
            assert!(
                connector
                    .poll("unused", TransportKind::Ble, 0, 50)
                    .unwrap()
                    .is_err()
            );
            assert_eq!(connector.ble_retry(50), (index as u32 + 1, seconds));
        }
        connector.reset(51);
        assert_eq!(connector.ble_retry(51), (0, 0));
    }

    #[test]
    fn failed_attempt_waits_one_second_and_obsolete_results_are_discarded() {
        let mut connector = Connector::default();
        let (tx, rx) = mpsc::sync_channel(1);
        connector.pending = Some((0, rx));
        tx.send(Err(io::Error::other("test refusal"))).unwrap();
        assert!(
            connector
                .poll("unused", TransportKind::Tcp, 9600, 50)
                .unwrap()
                .is_err()
        );
        assert_eq!(connector.next_ms, 1050);
        assert!(
            connector
                .poll("unused", TransportKind::Tcp, 9600, 1049)
                .is_none()
        );
        assert!(connector.pending.is_none());
        let (tx, rx) = mpsc::sync_channel(1);
        connector.pending = Some((connector.generation, rx));
        connector.reset(2000);
        tx.send(Err(io::Error::other("old endpoint"))).unwrap();
        assert!(
            connector
                .poll("unused", TransportKind::Tcp, 9600, 1000)
                .is_none()
        );
        assert!(connector.pending.is_none());
        assert_eq!(connector.next_ms, 2000);
    }

    #[test]
    fn port_12_queue_and_malformed_escape_keep_remaining_frames() {
        use std::{
            io::{Read, Write},
            net::TcpListener,
            time::{Duration, Instant},
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut transport =
            Transport::connect(&listener.local_addr().unwrap().to_string()).unwrap();
        let (mut peer, _) = listener.accept().unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        transport.send(12, &[192]).unwrap();
        assert_eq!(
            (transport.queued_frames(), transport.written_frames()),
            (1, 0)
        );
        transport.poll().unwrap();
        let mut wire = [0; 6];
        peer.read_exact(&mut wire).unwrap();
        assert_eq!(wire, [192, 219, 220, 219, 220, 192]);
        assert_eq!(
            (transport.queued_frames(), transport.written_frames()),
            (0, 1)
        );
        peer.write_all(&[192, 0, 1, 219, 42, 2, 192, 219, 220, 4, 192])
            .unwrap();
        let mut got = vec![];
        let deadline = Instant::now() + Duration::from_secs(2);
        while got.len() < 2 && Instant::now() < deadline {
            got.extend(transport.poll().unwrap());
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(got, vec![(0, vec![1, 2]), (192, vec![4])]);
        assert_eq!(transport.invalid_frames(), 1);
    }
}
