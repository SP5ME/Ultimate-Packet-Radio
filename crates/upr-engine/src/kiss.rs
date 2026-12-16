// SPDX-License-Identifier: GPL-3.0-only
//! Streaming KISS, Chepponis and Karn §§2–5. No checksum or acknowledgement.
const END: u8 = 0xc0;
const ESC: u8 = 0xdb;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    ToHost,
    ToTnc,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Data(Vec<u8>),
    TxDelay(u8),
    Persistence(u8),
    SlotTime(u8),
    FullDuplex(u8),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packet {
    pub port: u8,
    pub command: Command,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Port,
    Direction,
    Length,
    Overflow,
    TruncatedEscape,
}

impl Packet {
    pub fn encode(&self, direction: Direction) -> Result<Vec<u8>, Error> {
        use Command::*;
        if self.port > 15 {
            return Err(Error::Port);
        }
        let (kind, payload): (u8, &[u8]) = match &self.command {
            Data(data) => (0, data),
            _ if direction == Direction::ToHost => return Err(Error::Direction),
            TxDelay(v) => (1, std::slice::from_ref(v)),
            Persistence(v) => (2, std::slice::from_ref(v)),
            SlotTime(v) => (3, std::slice::from_ref(v)),
            FullDuplex(v) => (5, std::slice::from_ref(v)),
        };
        let mut wire = vec![END];
        for byte in std::iter::once(self.port << 4 | kind).chain(payload.iter().copied()) {
            match byte {
                END => wire.extend([ESC, 0xdc]),
                ESC => wire.extend([ESC, 0xdd]),
                v => wire.push(v),
            }
        }
        wire.push(END);
        Ok(wire)
    }
}

#[derive(PartialEq)]
enum State {
    Seeking,
    Frame,
    Escape,
}
pub struct Decoder {
    direction: Direction,
    limit: usize,
    state: State,
    buf: Vec<u8>,
}
impl Decoder {
    pub fn new(direction: Direction) -> Self {
        Self::with_limit(direction, 4096)
    }
    /// Limit counts unescaped bytes, including the type byte.
    pub fn with_limit(direction: Direction, limit: usize) -> Self {
        Self {
            direction,
            limit,
            state: State::Seeking,
            buf: Vec::new(),
        }
    }
    /// Discard any partial frame when the underlying connection is lost.
    pub fn reset(&mut self) {
        self.buf.clear();
        self.state = State::Seeking;
    }

    /// Consume the iterator fully before passing the next chunk.
    pub fn feed<'a>(
        &'a mut self,
        input: &'a [u8],
    ) -> impl Iterator<Item = Result<Packet, Error>> + 'a {
        input.iter().filter_map(|&b| self.push(b))
    }
    fn push(&mut self, byte: u8) -> Option<Result<Packet, Error>> {
        if byte == END {
            let result = match self.state {
                State::Escape => Some(Err(Error::TruncatedEscape)),
                State::Frame => self.finish(),
                State::Seeking => None,
            };
            self.buf.clear();
            self.state = State::Frame;
            return result;
        }
        let value = match self.state {
            State::Seeking => return None,
            State::Escape => {
                self.state = State::Frame;
                match byte {
                    0xdc => END,
                    0xdd => ESC,
                    _ => return None,
                }
            }
            State::Frame if byte == ESC => {
                self.state = State::Escape;
                return None;
            }
            State::Frame => byte,
        };
        if self.buf.len() == self.limit {
            self.reset();
            return Some(Err(Error::Overflow));
        }
        self.buf.push(value);
        None
    }

    fn finish(&self) -> Option<Result<Packet, Error>> {
        use Command::*;
        let (&tag, data) = self.buf.split_first()?;
        let command = match tag & 15 {
            0 => Data(data.to_vec()),
            _ if self.direction == Direction::ToHost => return None,
            1 | 2 | 3 | 5 if data.len() != 1 => return Some(Err(Error::Length)),
            1 => TxDelay(data[0]),
            2 => Persistence(data[0]),
            3 => SlotTime(data[0]),
            5 => FullDuplex(data[0]),
            _ => return None,
        };
        Some(Ok(Packet {
            port: tag >> 4,
            command,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_limit_and_recovery() {
        let mut d = Decoder::with_limit(Direction::ToHost, 2);
        let wire = [
            1, END, END, 0, ESC, 0xdc, END, 0, 1, 2, 3, 4, END, 0, 7, END,
        ];
        let data = |v| {
            Ok(Packet {
                port: 0,
                command: Command::Data(vec![v]),
            })
        };
        assert_eq!(
            d.feed(&wire).collect::<Vec<_>>(),
            [data(END), Err(Error::Overflow), data(7)]
        );
    }
    #[test]
    fn reset_discards_fragments() {
        let mut d = Decoder::new(Direction::ToHost);
        assert!(d.feed(&[END, 0, ESC]).next().is_none());
        d.reset();
        assert!(d.feed(&[0xdc, END]).next().is_none());
    }
}
