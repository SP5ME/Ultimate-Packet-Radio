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

/// Independent budgets in octets. `frame` includes the AX.25 header, not KISS.
/// Use the applicable directional N1 for I frames. UI never inherits session N1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub frame: usize,
    pub n1: u16,
    pub ui: u16,
    pub control: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Information,
    Supervision(Supervisory),
    Ui,
    Sabm,
    Sabme,
    Ua,
    Dm,
    Disc,
    Test,
    Xid,
    Frmr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Frame,
    Destination,
    Source,
    Role,
    Path,
    Control,
    Pid,
    Information,
    N1,
    Ui,
    ControlInfo,
    Profile,
}

/// Only validated addresses and available control octets are retained.
/// The path can be incomplete through Stage::Path. No payload is copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodeError {
    pub error: Error,
    pub stage: Stage,
    pub destination: Option<Address>,
    pub source: Option<Address>,
    pub path: Vec<Hop>,
    pub role: Option<Role>,
    pub cr: [Option<bool>; 2],
    pub control: [Option<u8>; 2],
    pub poll_final: Option<bool>,
    pub kind: Option<Kind>,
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

    fn check(self, f: &Frame<'_>, limits: Limits) -> Result<(), Error> {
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
        if matches!(f.body, Ui { pid: 0xff, .. } | Information { pid: 0xff, .. }) {
            return Err(Error::Unsupported);
        }
        let (size, limit, _) = Self::budget(f.body, limits);
        if size > usize::from(limit) || (v20 && size > 256) {
            return Err(Error::TooLong);
        }
        Ok(())
    }

    fn budget(body: Body<'_>, limits: Limits) -> (usize, u16, Stage) {
        use Body::*;
        match body {
            Information { info, .. } => (info.len(), limits.n1, Stage::N1),
            Ui { info, .. } => (info.len(), limits.ui, Stage::Ui),
            Test(data) | Xid(data) | Frmr(data) => (data.len(), limits.control, Stage::ControlInfo),
            _ => (0, 0, Stage::Profile),
        }
    }

    fn uniform(self) -> Limits {
        Limits {
            frame: usize::MAX,
            n1: self.max_info,
            ui: self.max_info,
            control: self.max_info,
        }
    }

    pub fn encode(self, f: &Frame<'_>) -> Result<Vec<u8>, Error> {
        self.encode_with(f, self.uniform())
    }

    /// Overrides max_info with explicit directional and interface limits.
    pub fn encode_with(self, f: &Frame<'_>, limits: Limits) -> Result<Vec<u8>, Error> {
        use Body::*;
        self.check(f, limits)?;
        let extra = match f.body {
            Information { .. } => 2 + usize::from(self.modulo == Modulo::Extended),
            Supervision { .. } => 1 + usize::from(self.modulo == Modulo::Extended),
            Ui { .. } => 2,
            _ => 1,
        };
        let size = 14 + f.path.len() * 7 + extra + Self::budget(f.body, limits).0;
        if size > limits.frame {
            return Err(Error::TooLong);
        }
        let mut out = Vec::with_capacity(size);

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

    /// Peek only at the two callsigns to look up a session before selecting modulo.
    /// The caller must still validate the whole frame before acting on it.
    pub fn addresses(mut bytes: &[u8]) -> Result<(Address, Address), Error> {
        let (destination, _, end) = Address::read(&mut bytes)?;
        if end {
            return Err(Error::InvalidAddress);
        }
        let (source, _, _) = Address::read(&mut bytes)?;
        Ok((destination, source))
    }

    /// Payload slices borrow the original frame. Only the bounded path is copied.
    pub fn decode(self, bytes: &[u8]) -> Result<Frame<'_>, Error> {
        self.decode_with(bytes, self.uniform()).map_err(|e| e.error)
    }

    /// Overrides max_info and retains partial header context on failure.
    pub fn decode_with(self, bytes: &[u8], limits: Limits) -> Result<Frame<'_>, DecodeError> {
        let mut ctx = DecodeError {
            error: Error::Truncated,
            stage: Stage::Frame,
            destination: None,
            source: None,
            role: None,
            path: Vec::new(),
            cr: [None; 2],
            control: [None; 2],
            poll_final: None,
            kind: None,
        };
        self.parse(bytes, limits, &mut ctx)
            .map_err(|error| DecodeError { error, ..ctx })
    }

    fn parse<'a>(
        self,
        mut bytes: &'a [u8],
        limits: Limits,
        ctx: &mut DecodeError,
    ) -> Result<Frame<'a>, Error> {
        if bytes.len() > limits.frame {
            return Err(Error::TooLong);
        }
        ctx.stage = Stage::Destination;
        let (destination, c, last) = Address::read(&mut bytes)?;
        ctx.destination = Some(destination);
        ctx.cr[0] = Some(c);
        if last {
            return Err(Error::InvalidAddress);
        }
        ctx.stage = Stage::Source;
        let (source, r, mut end) = Address::read(&mut bytes)?;
        ctx.source = Some(source);
        ctx.cr[1] = Some(r);
        ctx.stage = Stage::Role;
        if c == r {
            return Err(Error::InvalidRole);
        }
        let role = if c { Role::Command } else { Role::Response };
        ctx.role = Some(role);
        ctx.stage = Stage::Path;
        while !end {
            if ctx.path.len() == self.hops() {
                return Err(Error::TooManyHops);
            }
            let (address, repeated, last) = Address::read(&mut bytes)?;
            ctx.path.push(Hop { address, repeated });
            end = last;
        }
        ctx.stage = Stage::Control;
        let first = next(&mut bytes)?;
        ctx.control[0] = Some(first);
        let unnumbered = first & 3 == 3;
        let extended = !unnumbered && self.modulo == Modulo::Extended;
        if !extended {
            ctx.poll_final = Some(first & 16 != 0);
        }
        let kind = if unnumbered {
            match first & !16 {
                3 => Kind::Ui,
                0xe3 => Kind::Test,
                0xaf => Kind::Xid,
                0x87 => Kind::Frmr,
                0x2f => Kind::Sabm,
                0x6f => Kind::Sabme,
                0x63 => Kind::Ua,
                0x0f => Kind::Dm,
                0x43 => Kind::Disc,
                _ => return Err(Error::Unsupported),
            }
        } else if first & 1 == 0 {
            Kind::Information
        } else {
            Kind::Supervision(match first & 15 {
                1 => Supervisory::Rr,
                5 => Supervisory::Rnr,
                9 => Supervisory::Rej,
                13 => Supervisory::Srej,
                _ => return Err(Error::Unsupported),
            })
        };
        ctx.kind = Some(kind);
        let (ns, nr, poll_final) = if extended {
            let second = next(&mut bytes)?;
            ctx.control[1] = Some(second);
            ctx.poll_final = Some(second & 1 != 0);
            if first & 1 != 0 && first > 15 {
                return Err(Error::Unsupported);
            }
            (first >> 1, second >> 1, second & 1 != 0)
        } else {
            ((first & 15) >> 1, first >> 5, first & 16 != 0)
        };
        ctx.stage = Stage::Information;
        let body = match kind {
            Kind::Ui | Kind::Information => {
                ctx.stage = Stage::Pid;
                let pid = next(&mut bytes).map_err(|_| Error::MissingPid)?;
                if kind == Kind::Ui {
                    Body::Ui { pid, info: bytes }
                } else {
                    Body::Information {
                        ns,
                        nr,
                        pid,
                        info: bytes,
                    }
                }
            }
            Kind::Test => Body::Test(bytes),
            Kind::Xid => Body::Xid(bytes),
            Kind::Frmr => Body::Frmr(bytes),
            _ if !bytes.is_empty() => return Err(Error::UnexpectedInfo),
            Kind::Sabm => Body::Sabm,
            Kind::Sabme => Body::Sabme,
            Kind::Ua => Body::Ua,
            Kind::Dm => Body::Dm,
            Kind::Disc => Body::Disc,
            Kind::Supervision(kind) => Body::Supervision { kind, nr },
        };
        let frame = Frame {
            destination,
            source,
            path: std::mem::take(&mut ctx.path),
            role,
            poll_final,
            body,
        };
        if let Err(error) = self.check(&frame, limits) {
            ctx.path = frame.path;
            ctx.stage = match error {
                Error::TooLong
                    if self.revision == Revision::V20 && Self::budget(body, limits).0 > 256 =>
                {
                    Stage::Profile
                }
                Error::TooLong => Self::budget(body, limits).2,
                Error::InvalidRole => Stage::Role,
                _ => Stage::Profile,
            };
            return Err(error);
        }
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
