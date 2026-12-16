// SPDX-License-Identifier: GPL-3.0-only
//! Deterministic, single-threaded duplex byte stream without protocol knowledge.
use std::{cell::RefCell, collections::VecDeque, rc::Rc};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidLimit,
    Full,
    Empty,
    Disconnected,
}

struct Link {
    inbound: [VecDeque<u8>; 2],
    capacity: usize,
    max_read: usize,
}
/// Dropping either endpoint disconnects both and releases queued bytes.
/// Create a new pair and fresh decoders to reconnect.
pub struct Endpoint {
    link: Rc<RefCell<Option<Link>>>,
    side: usize,
}

pub fn pair(capacity: usize, max_read: usize) -> Result<(Endpoint, Endpoint), Error> {
    if capacity == 0 || max_read == 0 {
        return Err(Error::InvalidLimit);
    }
    let link = Rc::new(RefCell::new(Some(Link {
        inbound: Default::default(),
        capacity,
        max_read,
    })));
    Ok((
        Endpoint {
            link: Rc::clone(&link),
            side: 0,
        },
        Endpoint { link, side: 1 },
    ))
}

impl Endpoint {
    /// Writes are atomic, including when the receiver is slow.
    pub fn write(&self, data: &[u8]) -> Result<(), Error> {
        let mut shared = self.link.borrow_mut();
        let link = shared.as_mut().ok_or(Error::Disconnected)?;
        let queue = &mut link.inbound[1 - self.side];
        if data.len() > link.capacity - queue.len() {
            return Err(Error::Full);
        }
        queue.extend(data);
        Ok(())
    }
    pub fn read(&self, buffer: &mut [u8]) -> Result<usize, Error> {
        let mut shared = self.link.borrow_mut();
        let link = shared.as_mut().ok_or(Error::Disconnected)?;
        let queue = &mut link.inbound[self.side];
        if buffer.is_empty() {
            return Err(Error::InvalidLimit);
        }
        if queue.is_empty() {
            return Err(Error::Empty);
        }
        let n = buffer.len().min(link.max_read).min(queue.len());
        for (dst, byte) in buffer.iter_mut().zip(queue.drain(..n)) {
            *dst = byte;
        }
        Ok(n)
    }
    pub fn disconnect(&self) {
        self.link.borrow_mut().take();
    }
}
impl Drop for Endpoint {
    fn drop(&mut self) {
        self.disconnect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_queues_and_disconnect() {
        assert!(matches!(pair(0, 1), Err(Error::InvalidLimit)));
        let (a, b) = pair(2, 1).unwrap();
        let mut buf = [0; 2];
        a.write(&[1, 2]).unwrap();
        b.write(&[3]).unwrap();
        assert_eq!(a.read(&mut buf), Ok(1));
        assert_eq!(buf[0], 3);
        assert_eq!(a.read(&mut buf), Err(Error::Empty));
        assert_eq!(b.read(&mut buf), Ok(1));
        assert_eq!(buf[0], 1);
        drop(a);
        assert_eq!(b.read(&mut buf), Err(Error::Disconnected));
        assert_eq!(b.write(&[4]), Err(Error::Disconnected));
    }
}
