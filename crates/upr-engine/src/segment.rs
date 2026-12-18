// SPDX-License-Identifier: GPL-3.0-only
//! AX.25 v2.2 §6.6 and C6. The caller selects the agreed profile, enforces
//! per-frame N1 and supplies one ordered stream (I or UI) per link and generation.

pub const PID: u8 = 0x08;
const FIRST: u8 = 0x80;

/// PID and information field, excluding the AX.25 control field.
pub type Unit = (u8, Vec<u8>);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidPid,
    InvalidLength,
    TooLarge,
    Sequence,
    Timeout,
}

fn check_pid(pid: u8) -> Result<(), Error> {
    // No nested segmentation or two-octet PIDs in this profile.
    if matches!(pid, PID | 0xff) {
        Err(Error::InvalidPid)
    } else {
        Ok(())
    }
}

/// Split an application unit before assigning sequence numbers. N1 counts
/// information octets after the outer PID. Never emit a partial message.
pub fn split(pid: u8, data: &[u8], n1: usize) -> Result<Vec<Unit>, Error> {
    check_pid(pid)?;
    if !(1..=usize::from(u16::MAX)).contains(&n1) {
        return Err(Error::InvalidLength);
    }
    if data.len() <= n1 {
        return Ok(vec![(pid, data.to_vec())]);
    }
    if n1 < 3 {
        return Err(Error::InvalidLength);
    }
    let (first, rest) = data.split_at(n1 - 2);
    let subsequent = rest.chunks(n1 - 1);
    let count = subsequent.len();
    if count >= usize::from(FIRST) {
        return Err(Error::TooLarge);
    }
    let mut frames = Vec::with_capacity(count + 1);
    let mut info = Vec::with_capacity(n1);
    info.extend([FIRST | count as u8, pid]);
    info.extend_from_slice(first);
    frames.push((PID, info));
    for (i, part) in subsequent.enumerate() {
        let mut info = Vec::with_capacity(part.len() + 1);
        info.push((count - i - 1) as u8);
        info.extend_from_slice(part);
        frames.push((PID, info));
    }
    Ok(frames)
}

#[derive(Clone, Debug)]
struct Partial {
    pid: u8,
    remaining: u8,
    data: Vec<u8>,
    deadline: u64,
}

#[derive(Clone, Debug)]
pub struct Reassembler {
    limit: usize,
    tr210_ms: u64,
    partial: Option<Partial>,
}

impl Reassembler {
    /// Limit in application octets, excluding the original PID.
    pub fn new(limit: usize, tr210_ms: u64) -> Self {
        Self {
            limit,
            tr210_ms,
            partial: None,
        }
    }

    pub fn reset(&mut self) {
        self.partial = None;
    }

    pub fn deadline(&self) -> Option<u64> {
        self.partial.as_ref().map(|p| p.deadline)
    }

    /// Returns true only on the transition from reassembling to idle.
    pub fn expire(&mut self, now: u64) -> bool {
        if self.deadline().is_some_and(|end| now >= end) {
            self.reset();
            true
        } else {
            false
        }
    }

    /// Time is supplied in monotonic milliseconds. Errors release the entire
    /// accumulation. Only complete units are delivered to the caller.
    pub fn push(&mut self, now: u64, pid: u8, info: &[u8]) -> Result<Option<Unit>, Error> {
        if self.expire(now) {
            return Err(Error::Timeout);
        }
        let pending = self.partial.take();
        if pid != PID {
            if pending.is_some() {
                return Err(Error::Sequence);
            }
            check_pid(pid)?;
            if info.len() > self.limit {
                return Err(Error::TooLarge);
            }
            return Ok(Some((pid, info.to_vec())));
        }
        let (&header, payload) = info.split_first().ok_or(Error::InvalidLength)?;
        let remaining = header & !FIRST;
        let (pid, mut data, part) = match pending {
            None if header & FIRST != 0 && remaining != 0 => {
                let (&original, part) = payload.split_first().ok_or(Error::InvalidLength)?;
                check_pid(original)?;
                (original, Vec::new(), part)
            }
            Some(p) if header == p.remaining - 1 => (p.pid, p.data, payload),
            _ => return Err(Error::Sequence),
        };
        if part.is_empty() {
            return Err(Error::InvalidLength);
        }
        // Each later fragment needs at least one data octet. Bound storage
        // before extending and avoid speculative allocation from a wire count.
        if part.len() > self.limit - data.len()
            || usize::from(remaining) > self.limit - data.len() - part.len()
        {
            return Err(Error::TooLarge);
        }
        data.try_reserve_exact(part.len())
            .map_err(|_| Error::TooLarge)?;
        data.extend_from_slice(part);
        if remaining == 0 {
            return Ok(Some((pid, data)));
        }
        self.partial = Some(Partial {
            pid,
            remaining,
            data,
            deadline: now.saturating_add(self.tr210_ms),
        });
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comp006b_reference_octets() {
        let mut first = vec![0x81, 0xf0];
        first.extend([0x41; 254]);
        let last = vec![0, 0x42, 0x43, 0x44];
        let mut message = vec![0x41; 254];
        message.extend([0x42, 0x43, 0x44]);
        let mut rx = Reassembler::new(257, 10);
        assert_eq!(rx.push(2, 8, &first), Ok(None));
        assert_eq!(rx.push(3, 8, &last), Ok(Some((0xf0, message.clone()))));
        assert_eq!(rx.deadline(), None);
        assert_eq!(split(0xf0, &message, 256), Ok(vec![(8, first), (8, last)]));
    }

    #[test]
    fn count_boundaries_and_plain_data() {
        assert_eq!(split(1, b"abc", 3), Ok(vec![(1, b"abc".to_vec())]));
        assert_eq!(split(1, &[0; 256], 3), Err(Error::TooLarge));
        assert_eq!(split(1, &[0; 3], 2), Err(Error::InvalidLength));
        let parts = split(1, &[0; 255], 3).unwrap();
        assert_eq!(parts.len(), 128);
        assert_eq!(parts[0].1, [255, 1, 0]);
        let mut rx = Reassembler::new(255, 2);
        for (i, (pid, part)) in parts.iter().enumerate() {
            let got = rx.push(i as u64, *pid, part).unwrap();
            assert_eq!(got, (i == 127).then(|| (1, vec![0; 255])));
        }
    }

    #[test]
    fn tr210_next_segment_and_stream_isolation() {
        let mut a = Reassembler::new(3, 10);
        let mut b = Reassembler::new(3, 10);
        for rx in [&mut a, &mut b] {
            assert_eq!(rx.push(0, 8, &[130, 1, 10]), Ok(None));
        }
        assert_eq!(a.push(9, 8, &[1, 11]), Ok(None));
        assert_eq!(a.deadline(), Some(19));
        assert!(b.expire(10));
        assert!(!b.expire(11));
        assert_eq!(b.push(11, 8, &[0, 12]), Err(Error::Sequence));
        assert_eq!(a.push(19, 8, &[0, 12]), Err(Error::Timeout));
        assert_eq!(a.push(20, 1, &[13]), Ok(Some((1, vec![13]))));
    }

    #[test]
    fn malformed_missing_repeated_or_oversized_aborts_unit() {
        let mut rx = Reassembler::new(4, 10);
        for bad in [&[130, 1, 1][..], &[0, 2], &[1], &[], &[1, 2, 3, 4]] {
            assert_eq!(rx.push(0, 8, &[130, 1, 1]), Ok(None));
            assert!(rx.push(1, 8, bad).is_err());
            assert!(rx.partial.is_none());
        }
        assert_eq!(rx.push(2, 8, &[129, 8, 1]), Err(Error::InvalidPid));
        assert_eq!(rx.push(3, 8, &[130, 1, 1]), Ok(None));
        assert_eq!(rx.push(4, 8, &[1, 2]), Ok(None));
        assert_eq!(rx.push(5, 8, &[1, 2]), Err(Error::Sequence));
        assert_eq!(rx.push(6, 8, &[0, 3]), Err(Error::Sequence));
    }
}
