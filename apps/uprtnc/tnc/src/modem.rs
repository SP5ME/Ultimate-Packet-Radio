// SPDX-License-Identifier: GPL-3.0-only
//! Audio modem for 48 kHz mono signed PCM. Mark and space are physical symbols.
use std::f64::consts::TAU;

pub const RATE: usize = 48_000;

#[derive(Clone, Copy)]
pub struct Profile {
    pub baud: usize,
    pub rx: (u16, u16),
    pub tx: (u16, u16),
}

impl Profile {
    pub fn named(name: &str) -> Option<Self> {
        let (baud, rx, tx) = match name {
            "bell202" => (1200, (1200, 2200), (1200, 2200)),
            "originate" => (300, (2225, 2025), (1270, 1070)),
            "answer" => (300, (1270, 1070), (2225, 2025)),
            _ => return None,
        };
        Some(Self { baud, rx, tx })
    }
}

pub fn render(symbols: &[bool], profile: Profile) -> Vec<i16> {
    let samples_per_symbol = RATE / profile.baud;
    let omega = |frequency| TAU * f64::from(frequency) / RATE as f64;
    let mark_step = omega(profile.tx.0);
    let space_step = omega(profile.tx.1);
    let mut phase: f64 = 0.0;
    let mut pcm = Vec::with_capacity(symbols.len() * samples_per_symbol);
    for &mark in symbols {
        let step = if mark { mark_step } else { space_step };
        for _ in 0..samples_per_symbol {
            pcm.push((phase.sin() * 12_000.0) as i16);
            phase += step;
            if phase >= TAU {
                phase -= TAU;
            }
        }
    }
    pcm
}

struct Correlator {
    oscillator: Vec<(f64, f64)>,
    phase: usize,
    window: Vec<(f64, f64)>,
    pos: usize,
    sum: (f64, f64),
}

impl Correlator {
    fn new(frequency: u16, count: usize) -> Self {
        let (mut a, mut b) = (RATE, usize::from(frequency));
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let oscillator = (0..RATE / a)
            .map(|i| {
                let (sin, cos) = (TAU * f64::from(frequency) * i as f64 / RATE as f64).sin_cos();
                (cos, sin)
            })
            .collect();
        Self {
            oscillator,
            phase: 0,
            window: vec![(0.0, 0.0); count],
            pos: 0,
            sum: (0.0, 0.0),
        }
    }

    fn energy(&mut self, sample: f64) -> f64 {
        let (cos, sin) = self.oscillator[self.phase];
        self.phase = (self.phase + 1) % self.oscillator.len();
        let next = (sample * cos, sample * sin);
        let previous = std::mem::replace(&mut self.window[self.pos], next);
        self.pos = (self.pos + 1) % self.window.len();
        self.sum.0 += next.0 - previous.0;
        self.sum.1 += next.1 - previous.1;
        self.sum.0 * self.sum.0 + self.sum.1 * self.sum.1
    }
}

pub struct Receiver {
    mark: Correlator,
    space: Correlator,
    period: usize,
    phase: usize,
    tone: bool,
    carrier: bool,
    dc: f64,
}

impl Receiver {
    pub fn new(profile: Profile) -> Self {
        let period = RATE / profile.baud;
        Self {
            mark: Correlator::new(profile.rx.0, period),
            space: Correlator::new(profile.rx.1, period),
            period,
            phase: 0,
            tone: false,
            carrier: false,
            dc: 0.0,
        }
    }

    pub fn carrier(&self) -> bool {
        self.carrier
    }

    pub fn sample(&mut self, value: i16) -> Option<bool> {
        let raw = f64::from(value);
        self.dc += (raw - self.dc) / 256.0;
        let mark = self.mark.energy(raw - self.dc);
        let space = self.space.energy(raw - self.dc);
        let total = mark + space;
        let threshold = (self.period as f64 * 70.0).powi(2);
        let carrier = total > threshold;
        if !carrier {
            self.carrier = false;
            return None;
        }
        let different = if self.tone {
            space - mark
        } else {
            mark - space
        };
        if !self.carrier || different > total * 0.10 {
            self.tone = mark >= space;
            self.phase = 0;
        }
        self.carrier = true;
        self.phase = (self.phase + 1) % self.period;
        (self.phase == self.period / 2).then_some(self.tone)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hdlc;

    #[test]
    fn all_profiles_across_pcm_blocks() {
        let frame = b"\x82\xa0\xa4\xa6\x40\x40\x60\x9c\x60\x86\x82\x98\x98\x61\x03\xf0>\xc0\xdb";
        for (send, receive) in [
            ("bell202", "bell202"),
            ("originate", "answer"),
            ("answer", "originate"),
        ] {
            let pcm = render(&hdlc::encode(frame, 32), Profile::named(send).unwrap());
            let mut modem = Receiver::new(Profile::named(receive).unwrap());
            let mut hdlc = hdlc::Receiver::default();
            let mut frames = Vec::new();
            for block in pcm.chunks(997) {
                frames.extend(
                    block
                        .iter()
                        .filter_map(|&sample| modem.sample(sample))
                        .filter_map(|symbol| hdlc.symbol(symbol)),
                );
            }
            assert_eq!(frames, [frame.to_vec()], "{send} to {receive}");
        }
    }
}
