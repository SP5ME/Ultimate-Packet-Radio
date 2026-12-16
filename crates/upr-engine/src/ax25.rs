// SPDX-License-Identifier: GPL-3.0-only
//! AX.25 between the address field and the last information byte.
//! The caller supplies the link context. Flags, bit stuffing and FCS belong to the TNC.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Revision {
    V20,
    July1998,
    September2017,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modulo {
    Eight,
    Extended,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidCall,
    InvalidSsid,
    InvalidAddress,
    TooManyHops,
    InvalidRole,
    InvalidSequence,
    Truncated,
    MissingPid,
    UnexpectedInfo,
    TooLong,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Address {
    name: [u8; 6],
    pub ssid: u8,
}

impl Address {
    pub fn new(call: &str, ssid: u8) -> Result<Self, Error> {
        if call.is_empty() || call.len() > 6 || !call.bytes().all(valid_char) {
            return Err(Error::InvalidCall);
        }
        if ssid > 15 {
            return Err(Error::InvalidSsid);
        }
        let mut name = [b' '; 6];
        name[..call.len()].copy_from_slice(call.as_bytes());
        Ok(Self { name, ssid })
    }

    pub fn call(&self) -> &str {
        std::str::from_utf8(&self.name)
            .expect("validated ASCII")
            .trim_end()
    }

    fn write(self, flag: bool, last: bool, out: &mut Vec<u8>) -> Result<(), Error> {
        if self.ssid > 15 {
            return Err(Error::InvalidSsid);
        }
        out.extend(self.name.map(|c| c << 1));
        out.push((u8::from(flag) << 7) | 0x60 | (self.ssid << 1) | u8::from(last));
        Ok(())
    }

    fn read(bytes: &mut &[u8]) -> Result<(Self, bool, bool), Error> {
        let (raw, rest) = bytes.split_first_chunk::<7>().ok_or(Error::Truncated)?;
        *bytes = rest;
        let mut name = [b' '; 6];
        let mut padding = false;
        for (c, &wire) in name.iter_mut().zip(raw) {
            *c = wire >> 1;
            if wire & 1 != 0 {
                return Err(Error::InvalidAddress);
            }
            if *c == b' ' {
                padding = true;
            } else if padding || !valid_char(*c) {
                return Err(Error::InvalidCall);
            }
        }
        if name[0] == b' ' {
            return Err(Error::InvalidCall);
        }
        let flags = raw[6];
        if flags & 0x60 != 0x60 {
            return Err(Error::Unsupported);
        }
        Ok((
            Self {
                name,
                ssid: (flags >> 1) & 15,
            },
            flags & 128 != 0,
            flags & 1 != 0,
        ))
    }
}
fn valid_char(c: u8) -> bool {
    c.is_ascii_uppercase() || c.is_ascii_digit()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hop {
    pub address: Address,
    pub repeated: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Command,
    Response,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Supervisory {
    Rr = 1,
    Rnr = 5,
    Rej = 9,
    Srej = 13,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Body<'a> {
    Ui {
        pid: u8,
        info: &'a [u8],
    },
    Information {
        ns: u8,
        nr: u8,
        pid: u8,
        info: &'a [u8],
    },
    Supervision {
        kind: Supervisory,
        nr: u8,
    },
    Sabm,
    Sabme,
    Ua,
    Dm,
    Disc,
    Test(&'a [u8]),
    Xid(&'a [u8]),
    Frmr(&'a [u8]),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame<'a> {
    pub destination: Address,
    pub source: Address,
    pub path: Vec<Hop>,
    pub role: Role,
    pub poll_final: bool,
    pub body: Body<'a>,
}

#[derive(Debug, Clone, Copy)]
pub struct Codec {
    pub revision: Revision,
    pub modulo: Modulo,
    /// Maximum information bytes excluding PID, normally 256.
    pub max_info: u16,
}

fn next(bytes: &mut &[u8]) -> Result<u8, Error> {
    let (b, rest) = bytes.split_first().ok_or(Error::Truncated)?;
    *bytes = rest;
    Ok(*b)
}

impl Codec {
    fn hops(self) -> usize {
        if self.revision == Revision::July1998 {
            2
        } else {
            8
        }
    }

    fn check(self, f: &Frame<'_>) -> Result<(), Error> {
        use Body::*;
        use Role::*;
        let v20 = self.revision == Revision::V20;
        if f.path.len() > self.hops() {
            return Err(Error::TooManyHops);
        }
        if v20
            && (self.modulo == Modulo::Extended
                || matches!(
                    f.body,
                    Sabme
                        | Test(_)
                        | Xid(_)
                        | Supervision {
                            kind: Supervisory::Srej,
                            ..
                        }
                ))
        {
            return Err(Error::Unsupported);
        }
        match (f.body, f.role) {
            (Sabm | Sabme | Disc | Information { .. }, Response) | (Ua | Dm | Frmr(_), Command) => {
                return Err(Error::InvalidRole);
            }
            (
                Supervision {
                    kind: Supervisory::Srej,
                    ..
                },
                Command,
            ) if self.revision == Revision::September2017 => return Err(Error::InvalidRole),
            _ => {}
        }
        let info = match f.body {
            Ui { pid, info } | Information { pid, info, .. } => {
                if pid == 0xff {
                    return Err(Error::Unsupported);
                }
                info
            }
            Test(data) | Xid(data) | Frmr(data) => data,
            _ => &[],
        };
        if info.len() > usize::from(self.max_info) || (v20 && info.len() > 256) {
            return Err(Error::TooLong);
        }
        Ok(())
    }

    pub fn encode(self, f: &Frame<'_>) -> Result<Vec<u8>, Error> {
        use Body::*;
        self.check(f)?;
        let mut out = Vec::new();
        f.destination
            .write(f.role == Role::Command, false, &mut out)?;
        f.source
            .write(f.role == Role::Response, f.path.is_empty(), &mut out)?;
        for (index, hop) in f.path.iter().enumerate() {
            hop.address
                .write(hop.repeated, index + 1 == f.path.len(), &mut out)?;
        }
        let pf = u8::from(f.poll_final);
        let unnumbered = |code| code | (pf << 4);
        match f.body {
            Information { ns, nr, pid, info } => {
                if ns >= 128 {
                    return Err(Error::InvalidSequence);
                }
                self.numbered(&mut out, ns << 1, nr, pf)?;
                out.push(pid);
                out.extend_from_slice(info);
            }
            Supervision { kind, nr } => self.numbered(&mut out, kind as u8, nr, pf)?,
            Ui { pid, info } => {
                out.extend([unnumbered(3), pid]);
                out.extend_from_slice(info);
            }
            Sabm => out.push(unnumbered(0x2f)),
            Sabme => out.push(unnumbered(0x6f)),
            Ua => out.push(unnumbered(0x63)),
            Dm => out.push(unnumbered(0x0f)),
            Disc => out.push(unnumbered(0x43)),
            Test(data) => {
                out.push(unnumbered(0xe3));
                out.extend_from_slice(data);
            }
            Xid(data) => {
                out.push(unnumbered(0xaf));
                out.extend_from_slice(data);
            }
            Frmr(data) => {
                out.push(unnumbered(0x87));
                out.extend_from_slice(data);
            }
        }
        Ok(out)
    }

    // In basic mode N(R) shares the first control octet with N(S) or the S code.
    fn numbered(self, out: &mut Vec<u8>, first: u8, nr: u8, pf: u8) -> Result<(), Error> {
        match self.modulo {
            Modulo::Eight if first < 16 && nr < 8 => out.push(first | (pf << 4) | (nr << 5)),
            Modulo::Extended if nr < 128 => out.extend([first, (nr << 1) | pf]),
            _ => return Err(Error::InvalidSequence),
        }
        Ok(())
    }

    /// Payload slices borrow the original frame. Only the bounded path is copied.
    pub fn decode(self, mut bytes: &[u8]) -> Result<Frame<'_>, Error> {
        use Body::*;
        let (destination, c, last) = Address::read(&mut bytes)?;
        if last {
            return Err(Error::InvalidAddress);
        }
        let (source, r, mut end) = Address::read(&mut bytes)?;
        if c == r {
            return Err(Error::InvalidRole);
        }
        let mut path = Vec::new();
        while !end {
            if path.len() == self.hops() {
                return Err(Error::TooManyHops);
            }
            let (address, repeated, last) = Address::read(&mut bytes)?;
            path.push(Hop { address, repeated });
            end = last;
        }
        let first = next(&mut bytes)?;
        let mut poll_final = first & 16 != 0;
        let body = if first & 3 == 3 {
            let code = first & !16;
            match code {
                3 => Ui {
                    pid: next(&mut bytes).map_err(|_| Error::MissingPid)?,
                    info: bytes,
                },
                0xe3 => Test(bytes),
                0xaf => Xid(bytes),
                0x87 => Frmr(bytes),
                0x2f | 0x6f | 0x63 | 0x0f | 0x43 if !bytes.is_empty() => {
                    return Err(Error::UnexpectedInfo);
                }
                0x2f => Sabm,
                0x6f => Sabme,
                0x63 => Ua,
                0x0f => Dm,
                0x43 => Disc,
                _ => return Err(Error::Unsupported),
            }
        } else {
            let (control, nr) = match self.modulo {
                Modulo::Eight => (first & 15, first >> 5),
                Modulo::Extended => {
                    let second = next(&mut bytes)?;
                    poll_final = second & 1 != 0;
                    (first, second >> 1)
                }
            };
            if control & 1 == 0 {
                Information {
                    ns: control >> 1,
                    nr,
                    pid: next(&mut bytes).map_err(|_| Error::MissingPid)?,
                    info: bytes,
                }
            } else {
                let kind = match control {
                    1 => Supervisory::Rr,
                    5 => Supervisory::Rnr,
                    9 => Supervisory::Rej,
                    13 => Supervisory::Srej,
                    _ => return Err(Error::Unsupported),
                };
                if !bytes.is_empty() {
                    return Err(Error::UnexpectedInfo);
                }
                Supervision { kind, nr }
            }
        };
        let frame = Frame {
            destination,
            source,
            path,
            role: if c { Role::Command } else { Role::Response },
            poll_final,
            body,
        };
        self.check(&frame)?;
        Ok(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn address_boundaries() {
        for name in ["", "ABCDEFG", "AB C", "ź", "lower"] {
            assert_eq!(Address::new(name, 0), Err(Error::InvalidCall));
        }
        assert_eq!(Address::new("LOCAL", 16), Err(Error::InvalidSsid));
        assert_eq!(Address::new("SP5ME", 15).unwrap().call(), "SP5ME");
    }
}
