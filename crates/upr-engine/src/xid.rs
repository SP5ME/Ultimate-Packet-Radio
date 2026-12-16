// SPDX-License-Identifier: GPL-3.0-only
//! AX.25 v2.2 §§4.3.3.7, 6.3.2 and C5. One transaction per link.
//! Half-duplex profile. A format change requires a separate SABM(E).

use crate::ax25::{Modulo, Role};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Modulo,
    Unexpected,
    Timeout,
}

/// Each station advertises its own receive limits in bytes and frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Params {
    pub n1: u16,
    pub k: u8,
    /// Milliseconds. Also used for the management retry interval.
    pub t1: u16,
    pub n2: u8,
    pub modulo: Modulo,
    pub srej: bool,
    /// Explicit opt-in to the 2017 Fig. 4.5 bit 22 interpretation.
    pub segment: bool,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            n1: 256,
            k: 4,
            t1: 3000,
            n2: 10,
            modulo: Modulo::Eight,
            srej: false,
            segment: false,
        }
    }
}

impl Params {
    pub fn validate(self) -> Result<(), Error> {
        let max_k = match self.modulo {
            Modulo::Eight => 7,
            Modulo::Extended => 127,
        };
        if self.n1 == 0
            || self.n1 > u16::MAX / 8
            || !(1..=max_k).contains(&self.k)
            || self.t1 == 0
            || self.n2 == 0
        {
            return Err(Error::Invalid);
        }
        Ok(())
    }

    pub fn encode(self) -> Result<Vec<u8>, Error> {
        self.validate()?;
        let reject = if self.srej { 0x84 } else { 0x82 };
        let format = match self.modulo {
            Modulo::Eight => 0xa4,
            Modulo::Extended => 0xa8,
        };
        let options = if self.segment { 0x42 } else { 2 };
        let [nh, nl] = (self.n1 * 8).to_be_bytes();
        let [th, tl] = self.t1.to_be_bytes();
        Ok(vec![
            0x82, 0x80, 0, 23, 2, 2, 0x21, 0, 3, 3, reject, format, options, 6, 2, nh, nl, 8, 1,
            self.k, 9, 2, th, tl, 10, 1, self.n2,
        ])
    }

    // Missing PI keeps current value. Empty PV requests the profile default.
    fn parse(mut self, data: &[u8]) -> Result<Self, Error> {
        let [0x82, 0x80, hi, lo, fields @ ..] = data else {
            return Err(Error::Invalid);
        };
        if fields.len() != usize::from(u16::from_be_bytes([*hi, *lo])) {
            return Err(Error::Invalid);
        }
        let defaults = Self {
            modulo: self.modulo,
            k: if self.modulo == Modulo::Eight { 4 } else { 32 },
            srej: true,
            ..Self::default()
        };
        if fields.is_empty() {
            return Ok(defaults);
        }
        let mut fields = fields;
        let mut last = None;
        while !fields.is_empty() {
            let [pi, len, rest @ ..] = fields else {
                return Err(Error::Invalid);
            };
            if last.is_some_and(|p| p >= *pi) {
                return Err(Error::Invalid);
            }
            last = Some(*pi);
            let (pv, tail) = rest
                .split_at_checked(usize::from(*len))
                .ok_or(Error::Invalid)?;
            fields = tail;
            match (*pi, pv) {
                (2, [] | [0x21 | 0x41, 0]) => {} // respond with half duplex
                (3, []) => {
                    self.srej = defaults.srej;
                    self.segment = false;
                }
                (3, [reject, mode, extra]) => {
                    self.srej = match reject {
                        0x82 => false,
                        0x84 | 0x86 => true,
                        _ => return Err(Error::Invalid),
                    };
                    let modulo = match mode {
                        0xa4 => Modulo::Eight,
                        0xa8 => Modulo::Extended,
                        _ => return Err(Error::Invalid),
                    };
                    if modulo != self.modulo {
                        return Err(Error::Modulo);
                    }
                    if extra & !0x60 != 2 {
                        return Err(Error::Invalid);
                    }
                    self.segment = extra & 0x40 != 0;
                }
                (6, []) => self.n1 = defaults.n1,
                (6, _) => {
                    let bits = number(pv)?;
                    if bits % 8 != 0 {
                        return Err(Error::Invalid);
                    }
                    self.n1 = bits / 8;
                }
                (8, []) => self.k = defaults.k,
                (8, [k]) => self.k = *k,
                (9, []) => self.t1 = defaults.t1,
                (9, _) => self.t1 = number(pv)?,
                (10, []) => self.n2 = defaults.n2,
                (10, _) => self.n2 = number(pv)?.try_into().map_err(|_| Error::Invalid)?,
                (2 | 3 | 8, _) => return Err(Error::Invalid),
                _ => {} // ignore unknown parameters
            }
        }
        self.validate()?;
        Ok(self)
    }
}

fn number(bytes: &[u8]) -> Result<u16, Error> {
    bytes.iter().try_fold(0u16, |n, &byte| {
        n.checked_mul(256)
            .map(|v| v + u16::from(byte))
            .ok_or(Error::Invalid)
    })
}

#[derive(Debug, Clone, Copy)]
struct Pending {
    offer: Params,
    deadline: u64,
    retries: u8,
}

#[derive(Debug, Default, Clone)]
pub struct C5 {
    pending: Option<Pending>,
}

impl C5 {
    pub fn pending(&self) -> bool {
        self.pending.is_some()
    }

    pub fn start(&mut self, now: u64, local: Params) -> Result<Vec<u8>, Error> {
        if self.pending() {
            return Err(Error::Unexpected);
        }
        let data = local.encode()?;
        self.pending = Some(Pending {
            offer: local,
            deadline: now.saturating_add(local.t1.into()),
            retries: 0,
        });
        Ok(data)
    }

    /// The caller retains the last confirmed limits on refusal or timeout.
    pub fn refuse(&mut self) -> bool {
        self.pending.take().is_some()
    }

    pub fn tick(&mut self, now: u64) -> Result<Option<Vec<u8>>, Error> {
        let Some(p) = &mut self.pending else {
            return Ok(None);
        };
        if now < p.deadline {
            return Ok(None);
        }
        if p.retries == p.offer.n2 {
            self.pending = None;
            return Err(Error::Timeout);
        }
        p.retries += 1;
        p.deadline = now.saturating_add(p.offer.t1.into());
        p.offer.encode().map(Some)
    }

    /// Returns partner RX limits with agreed common options, plus an optional
    /// response (send with F=1). Invalid responses do not consume TM201.
    pub fn receive(
        &mut self,
        role: Role,
        pf: bool,
        data: &[u8],
        local: Params,
        current_peer: Params,
    ) -> Result<(Params, Option<Vec<u8>>), Error> {
        if !pf {
            return Err(Error::Unexpected);
        }
        let offer = match role {
            Role::Response => self.pending.ok_or(Error::Unexpected)?.offer,
            Role::Command => local,
        };
        offer.validate()?;
        if offer.modulo != current_peer.modulo {
            return Err(Error::Modulo);
        }
        let mut peer = current_peer.parse(data)?;
        peer.t1 = peer.t1.max(offer.t1);
        peer.n2 = peer.n2.max(offer.n2);
        peer.srej &= offer.srej;
        peer.segment &= offer.segment;
        let reply = match role {
            Role::Response => {
                self.pending = None;
                None
            }
            Role::Command => Some(
                Params {
                    n1: offer.n1,
                    k: offer.k,
                    ..peer
                }
                .encode()?,
            ),
        };
        Ok((peer, reply))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const COMP_002: &[u8] = &[
        0x82, 0x80, 0, 0x17, 2, 2, 0x21, 0, 3, 3, 0x82, 0xa4, 2, 6, 2, 2, 0, 8, 1, 1, 9, 2, 0x13,
        0x88, 10, 1, 10,
    ];

    #[test]
    fn directional_comp002() {
        let local = Params::default();
        let mut m = C5::default();
        let (peer, reply) = m
            .receive(Role::Command, true, COMP_002, local, local)
            .unwrap();
        assert_eq!(
            peer,
            Params {
                n1: 64,
                k: 1,
                t1: 5000,
                ..local
            }
        );
        assert_eq!(peer.encode().unwrap(), COMP_002);
        let mut expected = COMP_002.to_vec();
        expected[15] = 8;
        expected[19] = 4;
        assert_eq!(reply.unwrap(), expected);
    }

    #[test]
    fn defaults_omissions_and_bad_fields() {
        let p = Params {
            n1: 64,
            ..Params::default()
        };
        assert_eq!(p.parse(&[130, 128, 0, 2, 6, 0]).unwrap().n1, 256);
        assert_eq!(p.parse(&[130, 128, 0, 3, 99, 1, 0]), Ok(p));
        for n in 0..COMP_002.len() {
            assert!(p.parse(&COMP_002[..n]).is_err());
        }
        for fields in [
            &[6, 0, 6, 0][..],
            &[8, 0, 6, 0],
            &[6, 2, 2, 1],
            &[6, 3, 1, 0, 0],
            &[8, 1, 8],
            &[9, 1, 0],
            &[10, 1, 0],
            &[2, 2, 0x61, 0],
        ] {
            let mut v = vec![130, 128, 0, fields.len() as u8];
            v.extend(fields);
            assert_eq!(p.parse(&v), Err(Error::Invalid));
        }
    }

    #[test]
    fn retry_refusal_and_late_reply() {
        let p = Params {
            n2: 1,
            ..Params::default()
        };
        let mut m = C5::default();
        let command = m.start(5, p).unwrap();
        assert_eq!(m.tick(3004), Ok(None));
        assert_eq!(m.tick(3005), Ok(Some(command)));
        assert_eq!(
            m.receive(Role::Response, false, COMP_002, p, p),
            Err(Error::Unexpected)
        );
        assert_eq!(
            m.receive(Role::Response, true, &[], p, p),
            Err(Error::Invalid)
        );
        assert_eq!(m.tick(6005), Err(Error::Timeout));
        assert_eq!(m.tick(9005), Ok(None));
        m.start(9100, p).unwrap();
        assert!(m.refuse());
        assert_eq!(
            m.receive(Role::Response, true, COMP_002, p, p),
            Err(Error::Unexpected)
        );
    }

    #[test]
    fn negotiate_only_common_options() {
        let a = Params {
            modulo: Modulo::Extended,
            srej: true,
            segment: true,
            n1: 512,
            k: 32,
            ..Params::default()
        };
        let b = Params {
            segment: false,
            k: 8,
            n1: 256,
            t1: 4000,
            n2: 11,
            ..a
        };
        let mut initiator = C5::default();
        let cmd = initiator.start(0, a).unwrap();
        let (rx, reply) = C5::default()
            .receive(Role::Command, true, &cmd, b, b)
            .unwrap();
        assert_eq!(
            rx,
            Params {
                k: 32,
                n1: 512,
                ..b
            }
        );
        assert_eq!(
            initiator.receive(Role::Response, true, &reply.unwrap(), a, a),
            Ok((b, None))
        );
        assert!(!initiator.pending());
        assert_eq!(a.parse(COMP_002), Err(Error::Modulo));
    }
}
