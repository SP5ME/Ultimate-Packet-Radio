// SPDX-License-Identifier: GPL-3.0-only
//! AX.25 v2.2 §3 on the bit stream. Payloads exclude the FCS.
use std::collections::VecDeque;

pub const MIN_FRAME: usize = 15;
pub const MAX_FRAME: usize = 512;
const FLAG: u8 = 0x7e;

fn fcs(bytes: &[u8]) -> u16 {
    let mut crc = 0xffff;
    for &byte in bytes {
        crc ^= u16::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ if crc & 1 == 1 { 0x8408 } else { 0 };
        }
    }
    !crc
}

fn bits(byte: u8) -> impl Iterator<Item = bool> {
    (0..8).map(move |bit| byte & (1 << bit) != 0)
}

pub fn encode(frame: &[u8], lead_flags: usize) -> Vec<bool> {
    let mut wire = Vec::new();
    for _ in 0..lead_flags {
        wire.extend(bits(FLAG));
    }
    let mut ones = 0;
    for bit in frame
        .iter()
        .copied()
        .chain(fcs(frame).to_le_bytes())
        .flat_map(bits)
    {
        wire.push(bit);
        if bit {
            ones += 1;
            if ones == 5 {
                wire.push(false);
                ones = 0;
            }
        } else {
            ones = 0;
        }
    }
    for _ in 0..3 {
        wire.extend(bits(FLAG));
    }
    let mut mark = true;
    for bit in &mut wire {
        mark ^= !*bit;
        *bit = mark;
    }
    wire
}

#[derive(Default)]
pub struct Receiver {
    previous: Option<bool>,
    pending: VecDeque<bool>,
    shift: u8,
    active: bool,
    ones: u8,
    byte: u8,
    bit: u8,
    frame: Vec<u8>,
}

impl Receiver {
    pub fn symbol(&mut self, mark: bool) -> Option<Vec<u8>> {
        let bit = self.previous.replace(mark)? == mark;
        self.shift = (self.shift >> 1) | (u8::from(bit) << 7);
        self.pending.push_back(bit);
        if self.pending.len() > 8 {
            let oldest = self.pending.pop_front().unwrap();
            if self.active {
                self.data_bit(oldest);
            }
        }
        if self.pending.len() != 8 || self.shift != FLAG {
            return None;
        }
        let length = self.frame.len().saturating_sub(2);
        let valid = self.active
            && self.bit == 0
            && length >= MIN_FRAME
            && self.frame[length..] == fcs(&self.frame[..length]).to_le_bytes();
        let frame = valid.then(|| self.frame[..length].to_vec());
        self.active = true;
        self.pending.clear();
        self.ones = 0;
        self.byte = 0;
        self.bit = 0;
        self.frame.clear();
        frame
    }

    fn data_bit(&mut self, bit: bool) {
        if bit {
            self.ones += 1;
            if self.ones > 5 {
                self.active = false;
                return;
            }
            self.byte |= 1 << self.bit;
        } else if std::mem::take(&mut self.ones) == 5 {
            return;
        }
        self.bit += 1;
        if self.bit == 8 {
            if self.frame.len() == MAX_FRAME + 2 {
                self.active = false;
                return;
            }
            self.frame.push(self.byte);
            self.byte = 0;
            self.bit = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x25_fcs_check_value() {
        assert_eq!(fcs(b"123456789"), 0x906e);
    }

    #[test]
    fn stuffing_and_frame_boundaries() {
        let mut frame = vec![0xff; MAX_FRAME];
        frame[..4].copy_from_slice(&[0x7e, 0xc0, 0xdb, 0x00]);
        let mut receiver = Receiver::default();
        let frames: Vec<_> = encode(&frame, 8)
            .into_iter()
            .filter_map(|bit| receiver.symbol(bit))
            .collect();
        assert_eq!(frames, [frame]);
    }

    #[test]
    fn bad_fcs_does_not_poison_next_frame() {
        let frame = [0x00; 20];
        let good = encode(&frame, 8);
        let mut bad = good.clone();
        // In the zero-filled data, invert several consecutive NRZI symbols.
        // This changes two payload bits and leaves the original FCS on the wire.
        for symbol in &mut bad[69..73] {
            *symbol = !*symbol;
        }
        let mut receiver = Receiver::default();
        assert!(
            bad.into_iter()
                .all(|symbol| receiver.symbol(symbol).is_none())
        );
        assert_eq!(
            good.into_iter()
                .filter_map(|symbol| receiver.symbol(symbol))
                .collect::<Vec<_>>(),
            [frame.to_vec()]
        );
    }
}
