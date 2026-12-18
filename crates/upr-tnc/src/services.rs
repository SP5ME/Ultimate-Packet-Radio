// SPDX-License-Identifier: GPL-3.0-only
// Adapted for UPR Engine from UPR-Station 99365ae and UPR-Terminal 9e517ee:
// mheard, digipeat, automation, mailbox, yapp. Modified 2026-12-17.
// Copyright 2026 UltimatePR Station contributors.
//! Per-application radio services. Call with monotonic millisecond timestamps.
//! Only the caller can enable a beacon or submit a repeated frame for transmit.
use std::collections::VecDeque;
use upr_engine::{
    ax25::{Address, Codec, Frame, Hop, Modulo, Revision},
    link::{Engine, Error, Event, Route},
};

const RETENTION_MS: u64 = 10_800_000;
const MAX_ENTRIES: usize = 256;

// A monitor does not own the other stations' link state. Accept headers from
// either supported wire format but never infer their sequence numbers or PID.
fn monitored(bytes: &[u8]) -> Option<Frame<'_>> {
    if bytes.len() > 8300 {
        return None;
    }
    [Modulo::Eight, Modulo::Extended]
        .into_iter()
        .find_map(|modulo| {
            Codec {
                revision: Revision::September2017,
                modulo,
                max_info: 8191,
            }
            .decode(bytes)
            .ok()
        })
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub source: Address,
    pub destination: Address,
    pub route: Route,
    pub frames: u64,
    pub last_ms: u64,
    pub path: Vec<Hop>,
}

#[derive(Default)]
pub struct Heard {
    recent: VecDeque<Entry>,
}

impl Heard {
    /// Returns true only for the first observation of this source across all
    /// interfaces within the retention window. Each physical port counts separately.
    pub fn observe(&mut self, route: Route, local: Address, now_ms: u64, bytes: &[u8]) -> bool {
        let Some(frame) = monitored(bytes) else {
            return false;
        };
        let source = frame.source;
        if source == local || self.recent.front().is_some_and(|e| now_ms < e.last_ms) {
            return false;
        }
        self.recent.truncate(self.entries(now_ms).count());
        let first = !self.recent.iter().any(|e| e.source == source);
        let previous = self.recent.iter().position(|e| {
            e.source == source && e.route.interface == route.interface && e.route.port == route.port
        });
        let frames = previous
            .and_then(|i| self.recent.remove(i))
            .map_or(1, |entry| entry.frames.saturating_add(1));
        if self.recent.len() == MAX_ENTRIES {
            self.recent.pop_back();
        }
        self.recent.push_front(Entry {
            source,
            route,
            frames,
            last_ms: now_ms,
            destination: frame.destination,
            path: frame.path,
        });
        first
    }

    /// Newest first. Payload is intentionally not retained.
    pub fn entries(&self, now_ms: u64) -> impl Iterator<Item = &Entry> {
        self.recent
            .iter()
            .take_while(move |entry| now_ms.saturating_sub(entry.last_ms) < RETENTION_MS)
    }
}

/// Repeat only when this station is the first unused hop, all H bits form
/// a prefix, and our address occurs once. Preserve all non-H bits verbatim.
pub fn repeat(local: Address, bytes: &[u8]) -> Option<Vec<u8>> {
    let frame = monitored(bytes)?;
    if [frame.source, frame.destination].contains(&local) {
        return None;
    }
    let i = frame.path.iter().position(|hop| !hop.repeated)?;
    if frame.path[i].address != local
        || frame.path[i..].iter().any(|hop| hop.repeated)
        || frame.path.iter().filter(|hop| hop.address == local).count() != 1
    {
        return None;
    }
    let mut relay = bytes.to_vec();
    // Two endpoint addresses followed by seven octets per repeater.
    relay[(2 + i) * 7 + 6] |= 0x80;
    Some(relay)
}

/// One explicitly configured timer bound to a single transport generation.
/// Drop on detach. No startup transmission or catch-up bursts after a pause.
pub struct Beacon {
    route: Route,
    destination: Address,
    info: Vec<u8>,
    interval_ms: u64,
    last_ms: u64,
}

impl Beacon {
    pub fn new(
        route: Route,
        destination: Address,
        info: Vec<u8>,
        interval_ms: u64,
        now_ms: u64,
    ) -> Result<Self, Error> {
        if interval_ms < 1000 || route.port.0 > 15 || destination.ssid > 15 {
            return Err(Error::Configuration);
        }
        if info.is_empty() || info.len() > 256 {
            return Err(Error::Size);
        }
        Ok(Self {
            route,
            destination,
            info,
            interval_ms,
            last_ms: now_ms,
        })
    }

    pub fn tick(&mut self, engine: &mut Engine, now_ms: u64) -> Result<Vec<Event>, Error> {
        if now_ms.checked_sub(self.last_ms).ok_or(Error::Clock)? < self.interval_ms {
            return Ok(Vec::new());
        }
        self.last_ms = now_ms;
        engine.ui(self.route, self.destination, 0xf0, &self.info)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use upr_engine::{
        ax25::{Body, Role},
        link::{Config, Generation, Interface, Port},
    };
    const A: Route = Route {
        interface: Interface(1),
        port: Port(0),
        generation: Generation(1),
    };
    fn addr(name: &str) -> Address {
        Address::new(name, 0).unwrap()
    }
    fn ui(path: &[(&str, bool)]) -> Vec<u8> {
        Codec {
            revision: Revision::September2017,
            modulo: Modulo::Eight,
            max_info: 256,
        }
        .encode(&Frame {
            source: addr("A"),
            destination: addr("B"),
            path: path
                .iter()
                .map(|(call, repeated)| Hop {
                    address: addr(call),
                    repeated: *repeated,
                })
                .collect(),
            role: Role::Command,
            poll_final: false,
            body: Body::Ui {
                pid: 240,
                info: b"\x00\xdb\xc0",
            },
        })
        .unwrap()
    }
    #[test]
    fn heard_is_per_port_bounded_and_expires() {
        let mut h = Heard::default();
        let data = ui(&[]);
        let local = addr("ME");
        assert!(!h.observe(A, addr("A"), 0, &data));
        assert!(!h.observe(A, local, 0, &data[..13]));
        assert!(h.observe(A, local, 1, &data));
        assert!(!h.observe(Route { port: Port(1), ..A }, local, 2, &data));
        assert!(!h.observe(
            Route {
                generation: Generation(2),
                ..A
            },
            local,
            3,
            &data
        ));
        assert_eq!(h.entries(3).map(|e| e.frames).collect::<Vec<_>>(), [2, 1]);
        assert_eq!(h.entries(RETENTION_MS + 2).count(), 1);
        assert!(h.observe(A, local, RETENTION_MS + 3, &data));
        for n in 2..=257 {
            h.observe(
                Route {
                    interface: Interface(n),
                    ..A
                },
                local,
                RETENTION_MS + 4,
                &data,
            );
        }
        assert_eq!(h.entries(RETENTION_MS + 4).count(), 256);
        assert!(!h.entries(RETENTION_MS + 4).any(|e| e.route == A));
    }

    #[test]
    fn digipeating_advances_only_the_next_h_bit() {
        let me = addr("ME");
        let input = ui(&[("X", true), ("ME", false), ("Y", false)]);
        let mut expected = input.clone();
        expected[27] |= 128;
        assert_eq!(repeat(me, &input).unwrap(), expected);
        assert!(repeat(me, &expected).is_none());
        assert!(repeat(me, &ui(&[("X", false), ("ME", false)])).is_none());
        assert!(repeat(me, &ui(&[("ME", false), ("Y", true)])).is_none());
        assert!(repeat(me, &ui(&[("ME", true), ("ME", false)])).is_none());
        assert!(repeat(addr("A"), &ui(&[("A", false)])).is_none());
        assert!(repeat(addr("B"), &ui(&[("B", false)])).is_none());
    }

    #[test]
    fn beacon_waits_and_never_crosses_generations() {
        let mut engine = Engine::new(addr("A"));
        engine.attach(A, Config::default()).unwrap();
        let mut beacon = Beacon::new(A, addr("B"), vec![0, 219, 192], 1000, 10).unwrap();
        assert!(beacon.tick(&mut engine, 1009).unwrap().is_empty());
        assert_eq!(
            beacon.tick(&mut engine, 10010).unwrap(),
            [Event::Tx(A, ui(&[]))]
        );
        assert!(beacon.tick(&mut engine, 10010).unwrap().is_empty());
        engine.detach(A).unwrap();
        engine
            .attach(
                Route {
                    generation: Generation(2),
                    ..A
                },
                Config::default(),
            )
            .unwrap();
        assert!(beacon.tick(&mut engine, 11010).is_err());
    }
}

/// Application-owned in-memory store. The caller authenticates the recipient.
/// Persistence and terminal command parsing stay outside the store.
#[derive(Default)]
pub struct Mailbox {
    messages: Vec<Message>,
    last_id: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MailError {
    Full,
    Subject,
    Body,
    Address,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageType {
    Personal,
    Bulletin,
    Traffic,
}

impl MessageType {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Personal => "P",
            Self::Bulletin => "B",
            Self::Traffic => "T",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub id: u64,
    pub from: Address,
    pub to: Address,
    pub message_type: MessageType,
    pub subject: String,
    pub body: String,
    pub read: bool,
}

impl Mailbox {
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }
    pub fn unread_count(&self) -> usize {
        self.messages.iter().filter(|m| !m.read).count()
    }

    pub fn unread_for(&self, to: Address) -> usize {
        self.messages
            .iter()
            .filter(|m| !m.read && m.to == to)
            .count()
    }
    pub fn add(
        &mut self,
        from: Address,
        to: Address,
        subject: &str,
        body: &str,
    ) -> Result<u64, MailError> {
        self.add_typed(from, to, MessageType::Personal, subject, body)
    }

    pub fn add_typed(
        &mut self,
        from: Address,
        to: Address,
        message_type: MessageType,
        subject: &str,
        body: &str,
    ) -> Result<u64, MailError> {
        if self.messages.len() >= 1000 {
            return Err(MailError::Full);
        }
        if from.ssid > 15 || to.ssid > 15 {
            return Err(MailError::Address);
        }
        if subject.len() > 320
            || subject.chars().count() > 80
            || subject.chars().any(char::is_control)
        {
            return Err(MailError::Subject);
        }
        if body.len() > 8192 {
            return Err(MailError::Body);
        }
        let id = self.last_id.checked_add(1).ok_or(MailError::Full)?;
        self.messages.push(Message {
            id,
            from,
            to,
            message_type,
            subject: subject.into(),
            body: body.into(),
            read: false,
        });
        self.last_id = id;
        Ok(id)
    }
    pub fn read(&mut self, recipient: Address, id: u64) -> Option<&Message> {
        let message = self
            .messages
            .iter_mut()
            .find(|m| m.to == recipient && m.id == id)?;
        message.read = true;
        Some(message)
    }
    pub fn delete(&mut self, recipient: Address, id: u64) -> bool {
        if let Some(i) = self
            .messages
            .iter()
            .position(|m| m.to == recipient && m.id == id)
        {
            self.messages.remove(i);
            return true;
        }
        false
    }
}

#[test]
fn mail_is_bounded_and_address_scoped() {
    let a = Address::new("LOCAL", 1).unwrap();
    let b = Address::new("LOCAL", 2).unwrap();
    let mut store = Mailbox::default();
    assert_eq!(store.add(a, b, "\r", ""), Err(MailError::Subject));
    assert_eq!(
        store.add(a, b, "", "a".repeat(8193).as_str()),
        Err(MailError::Body)
    );
    let id = store.add(a, b, "Test", "Contents").unwrap();
    assert!(!store.delete(a, id));
    assert!(store.read(a, id).is_none());
    assert_eq!(store.unread_for(b), 1);
    assert_eq!(store.read(b, id).unwrap().body, "Contents");
    assert_eq!(store.unread_count(), 0);
    assert!(store.delete(b, id));
    assert!(store.add(a, b, "", "").unwrap() > id);
}

pub mod yapp {
    //! Classic YAPP 1.1 packet framing carried inside an AX.25 connected-mode
    //! information stream. This module deliberately does not implement YAPP-C.

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Error {
        TooLong,
        UnknownType(u8),
        Control,
        Header,
        Filename,
        Size,
        Length,
    }

    fn valid_name(s: &str) -> bool {
        if s.len() > 255 {
            return false;
        }
        let stem = s
            .split('.')
            .next()
            .unwrap_or_default()
            .trim_end()
            .to_ascii_uppercase();
        let device = matches!(
            stem.as_str(),
            "CON" | "PRN" | "NUL" | "AUX" | "CONIN$" | "CONOUT$"
        ) || matches!(
            stem.as_bytes(),
            [b'C', b'O', b'M', b'0'..=b'9'] | [b'L', b'P', b'T', b'0'..=b'9']
        );
        !device
            && !s.is_empty()
            && !s.ends_with(['.', ' '])
            && s.bytes().all(|b| b.is_ascii_graphic() || b == 32)
            && !s.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Packet {
        SendInit,
        Ready,
        ReceiveFile,
        AckEof,
        AckEot,
        CanAck,
        Header { filename: String, size: u64 },
        Data(Vec<u8>),
        Eof,
        Eot,
        NotReady(Vec<u8>),
        Cancel(Vec<u8>),
    }

    #[derive(Default, Debug)]
    pub struct Decoder {
        buffer: Vec<u8>,
    }

    impl Decoder {
        pub fn push(&mut self, bytes: &[u8]) -> Result<Vec<Packet>, Error> {
            let result = self.decode(bytes);
            if result.is_err() {
                self.buffer.clear();
            }
            result
        }
        fn decode(&mut self, bytes: &[u8]) -> Result<Vec<Packet>, Error> {
            if bytes.len() > 16384 - self.buffer.len() {
                return Err(Error::TooLong);
            }
            self.buffer.extend_from_slice(bytes);
            let mut packets = Vec::new();
            let mut pending = self.buffer.as_slice();
            while let Some((&kind, rest)) = pending.split_first() {
                let length = match kind {
                    0x03..=0x06 => 2,
                    0x01 | 0x02 | 0x15 | 0x18 => {
                        if rest.is_empty() {
                            break;
                        }
                        let body = if kind == 0x02 && rest[0] == 0 {
                            256
                        } else {
                            rest[0] as usize
                        };
                        2 + body
                    }
                    _ => return Err(Error::UnknownType(kind)),
                };
                if pending.len() < length {
                    break;
                }
                let frame = &pending[..length];
                pending = &pending[length..];
                let packet = match frame[0] {
                    0x05 if frame[1] == 0x01 => Packet::SendInit,
                    0x06 if frame[1] == 0x01 => Packet::Ready,
                    0x06 if frame[1] == 0x02 => Packet::ReceiveFile,
                    0x06 if frame[1] == 0x03 => Packet::AckEof,
                    0x06 if frame[1] == 0x04 => Packet::AckEot,
                    0x06 if frame[1] == 0x05 => Packet::CanAck,
                    0x05 | 0x06 => return Err(Error::Control),
                    0x01 => {
                        let fields = &frame[2..];
                        let name_end = fields
                            .iter()
                            .position(|byte| *byte == 0)
                            .ok_or(Error::Header)?;
                        let remainder = &fields[name_end + 1..];
                        let size_end = remainder
                            .iter()
                            .position(|byte| *byte == 0)
                            .ok_or(Error::Header)?;
                        if remainder[size_end + 1..]
                            .iter()
                            .any(|byte| !byte.is_ascii() || (*byte < 0x20 && *byte != 0))
                        {
                            return Err(Error::Header);
                        }
                        let filename = std::str::from_utf8(&fields[..name_end])
                            .map_err(|_| Error::Filename)?
                            .to_owned();
                        if !valid_name(&filename) {
                            return Err(Error::Filename);
                        }
                        let size = std::str::from_utf8(&remainder[..size_end])
                            .map_err(|_| Error::Size)?
                            .parse::<u64>()
                            .map_err(|_| Error::Size)?;
                        Packet::Header { filename, size }
                    }
                    0x02 => {
                        let count = if frame[1] == 0 {
                            256
                        } else {
                            frame[1] as usize
                        };
                        if frame.len() != count + 2 {
                            return Err(Error::Length);
                        }
                        Packet::Data(frame[2..].to_vec())
                    }
                    0x03 if frame[1] == 0x01 => Packet::Eof,
                    0x04 if frame[1] == 0x01 => Packet::Eot,
                    0x03 | 0x04 => return Err(Error::Control),
                    0x15 => Packet::NotReady(frame[2..].to_vec()),
                    0x18 => Packet::Cancel(frame[2..].to_vec()),
                    _ => unreachable!(),
                };
                packets.push(packet);
            }
            self.buffer.drain(..self.buffer.len() - pending.len());
            Ok(packets)
        }

        pub fn is_empty(&self) -> bool {
            self.buffer.is_empty()
        }
    }

    pub fn control(kind: u8) -> Vec<u8> {
        vec![0x06, kind]
    }

    pub fn not_ready(reason: &str) -> Vec<u8> {
        let text = reason.as_bytes();
        let text = &text[..text.len().min(u8::MAX as usize)];
        let mut packet = vec![0x15, text.len() as u8];
        packet.extend_from_slice(text);
        packet
    }

    pub fn send_init() -> [u8; 2] {
        [0x05, 0x01]
    }

    pub fn header(filename: &str, size: u64) -> Result<Vec<u8>, Error> {
        if !valid_name(filename) {
            return Err(Error::Filename);
        }
        let mut fields = filename.as_bytes().to_vec();
        fields.push(0);
        fields.extend_from_slice(size.to_string().as_bytes());
        fields.push(0);
        if fields.len() > u8::MAX as usize {
            return Err(Error::Header);
        }
        let mut packet = vec![0x01, fields.len() as u8];
        packet.extend(fields);
        Ok(packet)
    }

    pub fn data(bytes: &[u8]) -> Result<Vec<u8>, Error> {
        if bytes.is_empty() || bytes.len() > 256 {
            return Err(Error::Length);
        }
        let mut packet = vec![
            0x02,
            if bytes.len() == 256 {
                0
            } else {
                bytes.len() as u8
            },
        ];
        packet.extend_from_slice(bytes);
        Ok(packet)
    }

    pub fn end_of_file() -> [u8; 2] {
        [0x03, 0x01]
    }

    pub fn end_of_transfer() -> [u8; 2] {
        [0x04, 0x01]
    }

    pub fn cancel(reason: &str) -> Vec<u8> {
        let text = reason.as_bytes();
        let text = &text[..text.len().min(u8::MAX as usize)];
        let mut packet = vec![0x18, text.len() as u8];
        packet.extend_from_slice(text);
        packet
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn rejects_paths_and_recovers_after_invalid_input() {
            let mut d = Decoder::default();
            for name in ["..", "../secret", "a:b", "LPT1", "con.txt", "a\\b", "a\0b"] {
                assert_eq!(header(name, 1), Err(Error::Filename));
            }
            assert_eq!(d.push(b"\x01\x05..\x001\x00"), Err(Error::Filename));
            assert_eq!(d.push(&[0; 16385]), Err(Error::TooLong));
            assert_eq!(d.push(&[5, 1]).unwrap(), [Packet::SendInit]);
        }

        #[test]
        fn decodes_packets_split_across_ax25_information_frames() {
            let header = header("packet.bin", 513).unwrap();
            let mut decoder = Decoder::default();
            assert!(decoder.push(&header[..4]).unwrap().is_empty());
            assert_eq!(
                decoder.push(&header[4..]).unwrap(),
                vec![Packet::Header {
                    filename: "packet.bin".into(),
                    size: 513,
                }]
            );
            assert_eq!(decoder.push(&[0x05]).unwrap(), Vec::<Packet>::new());
            assert_eq!(
                decoder.push(&[0x01, 0x06, 0x04]).unwrap(),
                vec![Packet::SendInit, Packet::AckEot]
            );
        }

        #[test]
        fn data_packet_zero_length_encodes_256_octets() {
            let packet = data(&[0x5a; 256]).unwrap();
            let mut decoder = Decoder::default();
            assert_eq!(
                decoder.push(&packet).unwrap(),
                vec![Packet::Data(vec![0x5a; 256])]
            );
        }

        #[test]
        fn accepts_optional_header_fields_without_negotiating_yapp_c() {
            let mut decoder = Decoder::default();
            assert_eq!(
                decoder
                    .push(&[0x01, 7, b'a', 0, b'1', 0, b'X', b'Y', 0])
                    .unwrap(),
                vec![Packet::Header {
                    filename: "a".into(),
                    size: 1
                }]
            );
        }
    }
}
