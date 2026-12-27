// SPDX-License-Identifier: GPL-3.0-only
//! C4. A single deadline represents T1 when awaiting a reply and T3 when idle.
use super::*;
use Supervisory::*;

impl Peer {
    // §6.7.1.1: allow one direct round trip per radio leg. Keep
    // the negotiated T1 unchanged, including across link resets.
    fn base_t1(&self) -> u64 {
        u64::from(self.s.tx.t1) * (1 + self.path.len() as u64)
    }
    pub(super) fn waiting_write(&self) -> bool {
        self.control_write != 0
            || (self.s.state == Connected
                && !self.s.peer_busy
                && self.flight.front().is_some_and(|(_, t)| *t != 0))
    }
    pub(super) fn arm(&mut self, now: u64) {
        let idle = self.s.state == Connected && (self.flight.is_empty() || self.s.peer_busy);
        if idle {
            self.t1_started = None;
            self.deadline = now.saturating_add(self.cfg.t3);
        } else {
            self.start_t1(now);
        }
    }

    fn start_t1(&mut self, now: u64) {
        self.t1_started = Some(now);
        self.deadline = now.saturating_add(self.next_t1.max(self.base_t1()));
    }

    // TAPR R C4.7b. An answer after a retry is ambiguous and supplies no RTT sample.
    fn sample_t1(&mut self, now: u64) {
        let Some(started) = self.t1_started.take() else {
            return;
        };
        if self.cfg.revision == Revision::September2017
            && self.s.retries == 0
            && !self.waiting_write()
            && now > started
            && now <= self.deadline
        {
            let previous = self.smoothed_rtt.unwrap_or_else(|| self.base_t1());
            let estimate =
                ((7 * previous + now.saturating_sub(started)) / 8).min(u64::from(u16::MAX) * 9);
            self.smoothed_rtt = Some(estimate);
            self.next_t1 = 2 * estimate;
        }
    }
    pub(super) fn clear_link(&mut self) {
        self.s.tx_acked = 0;
        self.s.va = 0;
        self.s.vs = 0;
        self.s.vr = 0;
        self.s.retries = 0;
        self.s.peer_busy = false;
        self.busy = false;
        self.reject = false;
        self.t1_started = None;
        self.cancel_ack();
        self.control_write = 0;
        self.flight.clear();
        self.queue.clear();
        self.parts.clear();
        self.gaps.clear();
        self.assembly.reset();
        self.c5.refuse();
        self.cache_until = None;
    }
    pub(super) fn close(&mut self) {
        self.clear_link();
        self.ui.reset();
        self.s.state = Idle;
        self.out.push(Event::Closed(self.id));
    }
    fn setup(&self) -> Body<'static> {
        if self.s.rx.modulo == Modulo::Eight {
            Sabm
        } else {
            Sabme
        }
    }
    pub(super) fn establish(&mut self, now: u64) {
        if self.up() || matches!(self.s.state, FrameReject(_)) {
            self.out.push(Event::Reset(self.id))
        }
        self.clear_link();
        self.s.state = Connecting;
        self.tx(Command, true, self.setup());
        self.arm(now);
    }
    fn ready(&mut self, now: u64) {
        let reset = self.up() || matches!(self.s.state, FrameReject(_));
        self.clear_link();
        self.s.state = Connected;
        self.arm(now);
        self.out.push(if reset {
            Event::Reset(self.id)
        } else {
            Event::Connected(self.id)
        });
    }
    pub(super) fn status(&mut self, role: Role, pf: bool) {
        self.cancel_ack();
        let kind = if self.busy { Rnr } else { Rr };
        self.tx(
            role,
            pf,
            Supervision {
                kind,
                nr: self.s.vr,
            },
        );
    }
    fn schedule_ack(&mut self, now: u64, base: u8) {
        if self.ack_deadline.is_none() {
            // T2 is kept below T1 and derived from the negotiated T1 until
            // a separate configured timer is exposed by the runtime.
            self.ack_deadline = Some(now.saturating_add((self.s.tx.t1 as u64 / 2).max(1)));
            self.ack_nr = Some(base);
        }
    }
    fn cancel_ack(&mut self) {
        self.ack_deadline = None;
        self.ack_nr = None;
    }
    // V §2.3.4.3.3, fig. 9 and §2.4.5: retain the original diagnostic
    // through subsequent polls until SABM, DISC, DM or retry exhaustion.
    fn reject_frame(&mut self, now: u64, ctrl: u8, response: bool, reason: u8) {
        let state = self.s.vs << 1 | self.s.vr << 5 | u8::from(response) << 4;
        let info = [ctrl, state, reason];
        self.s.state = FrameReject(info);
        self.s.retries = 1;
        self.tx(Response, !response && ctrl & 16 != 0, Frmr(&info));
        self.arm(now);
    }
    pub(super) fn malformed(&mut self, e: ax25::DecodeError, now: u64) {
        let actionable = self.up()
            && e.path.iter().all(|h| h.repeated)
            && e.role.is_some()
            && e.poll_final.is_some()
            && matches!(
                e.stage,
                ax25::Stage::Information
                    | ax25::Stage::Profile
                    | ax25::Stage::Pid
                    | ax25::Stage::N1
                    | ax25::Stage::Control
            );
        let ctrl = e.control[0].unwrap_or_default();

        let response = e.role == Some(Response);
        let reason = match e.error {
            ax25::Error::UnexpectedInfo => 5,
            ax25::Error::TooLong => 4,
            _ => 1,
        };
        self.fault(Error::Decode(e));
        if actionable {
            if self.cfg.revision == Revision::V20 {
                self.reject_frame(now, ctrl, response, reason);
            } else {
                self.establish(now)
            }
        }
    }
    pub(super) fn incoming(&mut self, f: Frame<'_>, now: u64) {
        let pf = f.poll_final;
        let command = f.role == Command;
        if let FrameReject(info) = self.s.state
            && !matches!(f.body, Sabm | Disc | Dm)
        {
            if command {
                self.tx(Response, pf, Frmr(&info))
            }
            return;
        }
        if self.up() && self.cfg.revision == Revision::V20 {
            let flag = u8::from(pf) << 4;
            let invalid = match f.body {
                Information { nr, ns, .. }
                    if usize::from(self.distance(self.s.va, nr)) > self.flight.len() =>
                {
                    Some((nr << 5 | flag | ns << 1, 8))
                }
                Supervision { nr, kind }
                    if usize::from(self.distance(self.s.va, nr)) > self.flight.len() =>
                {
                    Some((nr << 5 | flag | kind as u8, 8))
                }
                Supervision { nr, kind } if !command && pf && self.s.state != Recovery => {
                    Some((nr << 5 | flag | kind as u8, 1))
                }
                Ua => Some((0x63 | flag, 1)),
                _ => None,
            };
            if let Some((ctrl, reason)) = invalid {
                self.fault(Error::Protocol);
                self.reject_frame(now, ctrl, !command, reason);
                return;
            }
        }
        if matches!(f.body, Sabm | Sabme) && (self.s.state == Idle || self.up()) {
            self.select_mode(if f.body == Sabm {
                Modulo::Eight
            } else {
                Modulo::Extended
            });
        }
        if self.s.state == Idle || (self.up() && matches!(f.body, Sabm | Sabme)) {
            self.path = f
                .path
                .into_iter()
                .rev()
                .map(|mut h| {
                    h.repeated = false;
                    h
                })
                .collect();
        }
        match f.body {
            Ui { pid, info } => {
                self.deliver(now, true, pid, info);
                if command && pf {
                    if self.up() {
                        self.status(Response, true)
                    } else {
                        self.tx(Response, true, Dm)
                    }
                }
            }
            Test(data) => {
                if command {
                    self.tx(Response, pf, Test(data))
                } else {
                    self.out
                        .push(Event::Test(self.route, self.remote, data.to_vec()))
                }
            }
            Xid(data) => self.xid(now, f.role, pf, data),
            // R C4.6b: crossed basic setup accepts the remote mode but still
            // awaits UA. FRMR restarts establishment in the older profile.
            // By contrast C4.6a DM(F=1) is a refusal, not a downgrade request.
            Sabm if self.s.state == Connecting && self.s.rx.modulo == Modulo::Extended => {
                self.tx(Response, pf, Ua);
                self.use_v20();
            }
            Frmr(_) if self.s.state == Connecting && self.s.rx.modulo == Modulo::Extended => {
                self.use_v20();
                self.establish(now);
            }
            Sabm | Sabme => {
                if f.body != self.setup() || self.s.state == Closing {
                    self.tx(Response, pf, Dm);
                    if self.s.state == Closing && self.cfg.revision == Revision::V20 {
                        self.close()
                    }
                } else {
                    self.tx(Response, pf, Ua);
                    // A simultaneous open still awaits the answer to our own poll (C4.2).
                    if self.s.state != Connecting {
                        self.ready(now)
                    }
                }
            }
            Disc => match self.s.state {
                Idle | Negotiating => self.tx(Response, pf, Dm),
                Connecting => {
                    self.tx(Response, pf, Dm);
                    if self.cfg.revision == Revision::V20 {
                        self.close()
                    }
                }
                Closing => self.tx(Response, pf, Ua),
                Connected | Recovery | FrameReject(_) => {
                    self.tx(Response, pf, Ua);
                    self.close()
                }
            },
            Ua => match self.s.state {
                Connecting if pf => {
                    self.sample_t1(now);
                    self.ready(now)
                }
                Closing if pf => self.close(),
                Connected | Recovery => {
                    self.fault(Error::Protocol);
                    self.establish(now)
                }
                _ => {}
            },
            Dm | Frmr(_) if self.c5.pending() && (pf || matches!(f.body, Frmr(_))) => {
                self.c5.refuse();
                self.negotiation_failed(now, Error::Refused)
            }
            Dm => match self.s.state {
                Connecting | Closing if pf => self.close(),
                Connected | Recovery | FrameReject(_) => self.close(),
                _ => {}
            },
            Frmr(_) => {
                if self.up() {
                    self.establish(now)
                }
            }
            _ if !self.up() => {
                if command && (self.s.state == Idle || (self.s.state == Closing && pf)) {
                    self.tx(Response, pf, Dm)
                }
            }
            Supervision { kind, nr } => self.supervisory(now, f.role, pf, kind, nr),
            Information { ns, nr, pid, info } => {
                if !self.ack(nr, now) {
                    return;
                }
                self.information(now, pf, ns, pid, info);
                self.flush(now);
            }
        }
    }

    fn use_v20(&mut self) {
        self.select_mode(Modulo::Eight);
        self.cfg.revision = Revision::V20;
        self.cfg.ui_segment = false;
        self.ui.reset();
        self.s.rx.n1 = self.s.rx.n1.min(256);
        self.cfg.params.n1 = self.s.rx.n1;
        self.s.rx.srej = false;
        self.s.rx.segment = false;
        self.s.tx = Self::initial_tx(self.s.rx, self.tx_limit);
    }

    fn negotiation_failed(&mut self, now: u64, error: Error) {
        self.fault(error);
        if self.s.state == Negotiating {
            self.use_v20();
            self.establish(now)
        } else {
            self.flush(now)
        }
    }
    fn xid(&mut self, now: u64, role: Role, pf: bool, data: &[u8]) {
        if matches!(self.s.state, Connecting | Closing) {
            return;
        }
        let mut next = self.c5.clone();
        let mut result = next.receive(role, pf, data, self.s.rx, self.s.tx);
        // Only a disconnected responder may select a different numbering mode.
        if result == Err(xid::Error::Modulo) && self.s.state == Idle && role == Command {
            let mode = if self.s.rx.modulo == Modulo::Eight {
                Modulo::Extended
            } else {
                Modulo::Eight
            };
            let mut rx = self.cfg.params;
            rx.modulo = mode;
            if mode == Modulo::Eight {
                rx.k = rx.k.min(7)
            }
            result = next.receive(role, pf, data, rx, Self::initial_tx(rx, self.tx_limit));
            if result.is_ok() {
                self.select_mode(mode)
            }
        }
        match result {
            Err(e) => self.fault(Error::Negotiation(e)),
            Ok((mut tx, answer)) => {
                tx.n1 = tx.n1.min(self.tx_limit);
                // Never renumber or resize an I already transmitted, or change a C6
                // sequence in flight. Reject an incompatible offer at this boundary.
                if self.flight.len() > usize::from(tx.k)
                    || self
                        .flight
                        .iter()
                        .map(|(unit, _)| unit)
                        .chain(&self.parts)
                        .any(|(pid, b)| {
                            b.len() > usize::from(tx.n1) || (*pid == segment::PID && !tx.segment)
                        })
                    || (!tx.srej && !self.gaps.is_empty())
                {
                    self.fault(Error::Refused);
                    if role == Response {
                        self.c5.refuse();
                    }
                    return;
                }
                self.c5 = next;
                self.s.tx = tx;
                if let Some(reply) = answer {
                    self.tx(Response, true, Xid(&reply))
                }
                if self.s.state == Idle {
                    self.cache_until = Some(now.saturating_add(self.cfg.t3))
                } else {
                    self.out.push(Event::Negotiated(self.id, tx));
                    if self.s.state == Negotiating && role == Response {
                        self.establish(now)
                    } else {
                        self.flush(now)
                    }
                }
            }
        }
    }

    fn deliver(&mut self, now: u64, ui: bool, pid: u8, info: &[u8]) {
        let enabled = if ui {
            self.cfg.ui_segment
        } else {
            self.s.rx.segment
        };
        if pid == segment::PID && !enabled {
            self.fault(Error::Protocol);
            return;
        }
        let buffer = if ui { &mut self.ui } else { &mut self.assembly };
        match buffer.push(now, pid, info) {
            Err(e) => self.fault(Error::Segment(e)),
            Ok(Some((pid, data))) => self.out.push(if ui {
                Event::Ui(self.route, self.remote, pid, data)
            } else {
                Event::Data(self.id, pid, data)
            }),
            Ok(None) => {}
        }
    }
    fn modulus(&self) -> u8 {
        if self.s.rx.modulo == Modulo::Eight {
            8
        } else {
            128
        }
    }
    pub(super) fn distance(&self, from: u8, to: u8) -> u8 {
        to.wrapping_sub(from) & (self.modulus() - 1)
    }
    fn advance(&self, n: u8) -> u8 {
        (n + 1) & (self.modulus() - 1)
    }
    fn ack(&mut self, nr: u8, now: u64) -> bool {
        let count = usize::from(self.distance(self.s.va, nr));
        if count > self.flight.len() {
            self.fault(Error::Sequence);
            self.establish(now);
            return false;
        }
        self.s.tx_acked = self.s.tx_acked.saturating_add(count as u64);
        self.flight.drain(..count);
        self.s.va = nr;
        if self.s.state == Connected && (count > 0 || self.flight.is_empty()) {
            self.arm(now)
        }
        true
    }
    fn repeat(&mut self, index: usize) {
        let (pid, data) = self.flight[index].0.clone();
        let ns = self.s.va.wrapping_add(index as u8) & (self.modulus() - 1);
        self.tx(
            Command,
            false,
            Information {
                ns,
                nr: self.s.vr,
                pid,
                info: &data,
            },
        );
    }
    fn supervisory(&mut self, now: u64, role: Role, pf: bool, kind: Supervisory, nr: u8) {
        let final_reply = role == Response && pf && self.s.state == Recovery;
        if kind == Srej && (!self.s.tx.srej || role != Response) {
            self.fault(Error::Protocol);
            return;
        }
        // §4.3.2.4: F=0 requests exactly N(R), with no cumulative ACK.
        if (kind != Srej || pf) && !self.ack(nr, now) {
            return;
        }
        let was_busy = self.s.peer_busy;
        self.s.peer_busy = kind == Rnr;
        if role == Command && pf {
            self.status(Response, true)
        }
        if final_reply {
            self.control_write = 0;
            self.s.state = Connected;
            self.s.retries = 0;
        }
        if kind == Srej {
            let i = usize::from(self.distance(self.s.va, nr));
            if i < self.flight.len() {
                self.repeat(i)
            } else {
                self.fault(Error::Sequence);
                self.establish(now);
                return;
            }
        } else if !self.s.peer_busy && (kind == Rej || final_reply || was_busy) {
            for i in 0..self.flight.len() {
                self.repeat(i)
            }
        }
        if self.s.state == Connected && (final_reply || was_busy || kind != Rr) {
            self.arm(now)
        }
        self.flush(now)
    }
    fn information(&mut self, now: u64, poll: bool, ns: u8, pid: u8, info: &[u8]) {
        if self.busy {
            self.status(Response, poll);
            return;
        }
        let had_gaps = !self.gaps.is_empty();
        if ns == self.s.vr {
            let previous_vr = self.s.vr;
            self.reject = false;
            self.deliver(now, false, pid, info);
            self.s.vr = self.advance(self.s.vr);
            while let Some(i) = self.gaps.iter().position(|(n, _)| *n == self.s.vr) {
                let (_, (pid, bytes)) = self.gaps.swap_remove(i);
                self.deliver(now, false, pid, &bytes);
                self.s.vr = self.advance(self.s.vr);
            }
            if self.gaps.is_empty() {
                let window_ack = self.ack_nr.is_some_and(|nr| {
                    self.distance(nr, self.s.vr) >= self.s.rx.k.saturating_sub(1)
                });
                let batchable = info.len() >= (usize::from(self.s.rx.n1) / 4).max(16);
                if poll || pid == segment::PID || had_gaps || window_ack || !batchable {
                    self.status(Response, poll)
                } else {
                    self.schedule_ack(now, previous_vr);
                }
            } else {
                self.cancel_ack();
                self.tx(
                    Response,
                    poll,
                    Supervision {
                        kind: Srej,
                        nr: self.s.vr,
                    },
                )
            }
            return;
        }
        let ahead = self.distance(self.s.vr, ns);
        if self.s.tx.srej && ahead < self.s.rx.k.min(self.modulus() / 2) {
            if !self.gaps.iter().any(|(n, _)| *n == ns) {
                self.gaps.push((ns, (pid, info.to_vec())))
            }
            self.cancel_ack();
            self.tx(
                Response,
                poll,
                Supervision {
                    kind: Srej,
                    nr: self.s.vr,
                },
            );
        } else if self.advance(ns) == self.s.vr {
            if poll {
                self.status(Response, true)
            } else {
                self.schedule_ack(now, self.s.vr)
            }
        } else if !self.reject {
            self.reject = true;
            self.cancel_ack();
            self.tx(
                Response,
                poll,
                Supervision {
                    kind: Rej,
                    nr: self.s.vr,
                },
            );
        } else if poll {
            self.status(Response, true)
        }
    }

    // Split only at dispatch, after the latest peer N1 has been applied.
    pub(super) fn flush(&mut self, now: u64) {
        if self.s.state != Connected || self.s.peer_busy || self.c5.pending() {
            return;
        }
        while self.flight.len() < usize::from(self.s.tx.k) {
            if self.parts.is_empty() {
                let Some((pid, data, offset)) = self.queue.pop_front() else {
                    break;
                };
                let n = usize::from(self.s.tx.n1);
                if offset > 0 || (pid == 0xf0 && !self.s.tx.segment && data.len() > n) {
                    // F0 stream: retain one cursor, not a copy of the remaining suffix.
                    let end = (offset + n).min(data.len());
                    self.parts.push_back((pid, data[offset..end].to_vec()));
                    if end < data.len() {
                        self.queue.push_front((pid, data, end))
                    }
                } else if data.len() <= n {
                    self.parts.push_back((pid, data))
                } else if self.s.tx.segment {
                    match segment::split(pid, &data, n) {
                        Ok(v) => self.parts = v.into(),
                        Err(e) => {
                            self.fault(Error::Segment(e));
                            continue;
                        }
                    }
                } else {
                    self.fault(Error::Size);
                    continue;
                }
            }
            let (pid, data) = self.parts.pop_front().unwrap();
            // An outgoing I frame carries the current N(R), so it satisfies
            // any delayed receive acknowledgement for this link.
            self.cancel_ack();
            self.tx(
                Command,
                false,
                Information {
                    ns: self.s.vs,
                    nr: self.s.vr,
                    pid,
                    info: &data,
                },
            );
            if self.flight.is_empty() {
                self.start_t1(now)
            }
            self.flight.push_back(((pid, data), 0));
            self.s.vs = self.advance(self.s.vs)
        }
    }
    pub(super) fn tick(&mut self, now: u64) {
        if self.assembly.expire(now) {
            self.fault(Error::Segment(segment::Error::Timeout))
        }
        if self.ui.expire(now) {
            self.fault(Error::Segment(segment::Error::Timeout))
        }
        if self.cache_until.is_some_and(|t| t <= now) {
            self.cache_until = None;
            self.s.tx = Self::initial_tx(self.s.rx, self.tx_limit);
        }
        match self.c5.tick(now) {
            Ok(Some(x)) => self.tx(Command, true, Xid(&x)),
            Err(e) => self.negotiation_failed(now, Error::Negotiation(e)),
            Ok(None) => {}
        }
        if self.ack_deadline.is_some_and(|t| t <= now) {
            self.status(Response, false);
        }
        if matches!(self.s.state, Idle | Negotiating) || self.waiting_write() || self.deadline > now
        {
            return;
        }
        if self.s.retries >= self.s.tx.n2 {
            self.fault(Error::Timeout);
            if matches!(self.s.state, FrameReject(_)) {
                self.establish(now)
            } else {
                // AX.25 v2.2 SDL C4.5c takes precedence over §6.4.11.
                if self.s.state == Recovery && self.cfg.revision != Revision::V20 {
                    self.tx(Response, false, Dm);
                }
                self.close()
            }
            return;
        }
        self.s.retries += 1;
        if self.cfg.revision == Revision::September2017 && self.t1_started.is_some() {
            let estimate = self.smoothed_rtt.unwrap_or_else(|| self.base_t1());
            self.next_t1 = 2 * estimate + 250 * u64::from(self.s.retries);
        }
        match self.s.state {
            Connecting => self.tx(Command, true, self.setup()),
            FrameReject(info) => self.tx(Response, false, Frmr(&info)),
            Closing => self.tx(Command, true, Disc),
            Recovery | Connected => {
                self.s.state = Recovery;
                self.status(Command, true)
            }
            Idle | Negotiating => unreachable!(),
        }
        self.arm(now);
    }
}
