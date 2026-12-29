// SPDX-License-Identifier: GPL-3.0-only
//! Project UPR Engine sessions onto the eight operator slots used by both products.
//! AX.25 timers, queues, peer sequence state and retransmissions live only in Engine.
use crate::ax25::{Call, Frame};
use upr_engine::{
    ax25::{Body, Codec, Hop, Modulo, Revision, Role},
    link::{self, Event as Radio, Generation, Interface, Port, Route, SessionId},
};

pub const SESSIONS: usize = 8;
const INTERFACES: usize = 32;
const MAX_SEND: usize = 16 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Negotiating,
    Connecting,
    Connected,
    Disconnecting,
}

pub struct Session {
    id: SessionId,
    announced: bool,
    pub incoming: bool,
    pub interface: usize,
    pub remote: Call,
    pub state: State,
    pub extended: bool,
    pub tx_acked: u64,
    pub tx_written: u64,
    buffered: usize,
    tx_n1: usize,
}
impl Session {
    pub fn buffered(&self) -> usize {
        self.buffered
    }
}
#[derive(Debug)]
pub enum Event {
    Established(usize),
    Restored(usize),
    Transmit(Frame),
    TransmitOn(usize, Frame),
    Status(usize, String),
    Notice(usize, String),
    Diagnostic(usize, String, String),
    Data(usize, Vec<u8>),
}

#[derive(Default)]
struct Binding {
    port: u8,
    generation: u64,
    route: Option<Route>,
}
pub struct Engine {
    inner: link::Engine,
    now: u64,
    bindings: [Binding; INTERFACES],
    pub local: Call,
    pub sessions: [Option<Session>; SESSIONS],
    pub accept: bool,
    pub incoming_limit: usize,
    pub t1: u64,
    pub t3: u64,
    pub n2: u8,
    pub paclen: usize,
    pub modulo_128: bool,
    pub autonegotiation: bool,
}

fn hops(path: &[Call]) -> Vec<Hop> {
    path.iter()
        .map(|call| Hop {
            address: call.address(),
            repeated: false,
        })
        .collect()
}
fn error(e: link::Error) -> String {
    format!("AX.25: {e:?}")
}
fn fault(slot: usize, e: link::Error) -> Event {
    let summary = if let link::Error::Decode(d) = &e {
        let call = |addr: Option<upr_engine::ax25::Address>| {
            addr.map(|a| Call::from_address(a).to_string())
                .unwrap_or_else(|| "?".into())
        };
        let bit = |v: Option<bool>| match v {
            Some(true) => '1',
            Some(false) => '0',
            None => '?',
        };
        let kind = d
            .kind
            .map(|k| format!("{k:?}").to_ascii_uppercase())
            .unwrap_or_else(|| "?".into());
        format!(
            "{:?} · {} → {} | {kind} | C/R={}{} | P/F={}",
            d.error,
            call(d.source),
            call(d.destination),
            bit(d.cr[0]),
            bit(d.cr[1]),
            bit(d.poll_final)
        )
    } else {
        format!("{e:?}")
    };
    Event::Diagnostic(slot, summary, error(e))
}
impl Engine {
    pub fn new(local: Call) -> Self {
        Self {
            inner: link::Engine::new(local.address()),
            now: 0,
            bindings: std::array::from_fn(|_| Binding::default()),
            local,
            sessions: std::array::from_fn(|_| None),
            accept: true,
            incoming_limit: SESSIONS,
            t1: 5000,
            t3: 180000,
            n2: 10,
            paclen: 128,
            modulo_128: false,
            autonegotiation: false,
        }
    }
    pub fn set_port(&mut self, interface: usize, port: u8) {
        if let Some(binding) = self.bindings.get_mut(interface) {
            binding.port = port;
        }
    }
    fn route(&mut self, interface: usize) -> Result<Route, String> {
        let binding = self
            .bindings
            .get_mut(interface)
            .ok_or("Invalid interface")?;
        if let Some(route) = binding.route {
            return Ok(route);
        }
        let mut cfg = link::Config {
            t3: self.t3,
            max_message: MAX_SEND,
            queue: 128,
            ..Default::default()
        };
        cfg.params.t1 = self.t1.try_into().map_err(|_| "T1 exceeds XID width")?;
        cfg.params.n2 = self.n2;
        cfg.params.modulo = if self.modulo_128 {
            Modulo::Extended
        } else {
            Modulo::Eight
        };
        let paclen = u16::try_from(self.paclen)
            .ok()
            .filter(|n| (1..=256).contains(n))
            .ok_or("Invalid PACLEN")?;
        binding.generation = binding
            .generation
            .checked_add(1)
            .ok_or("Generation exhausted")?;
        let route = Route {
            interface: Interface(interface as u16),
            port: Port(binding.port),
            generation: Generation(binding.generation),
        };
        self.inner.attach(route, cfg).map_err(error)?;
        if let Err(e) = self.inner.set_tx_limit(route, paclen) {
            let _ = self.inner.detach(route);
            return Err(error(e));
        }
        binding.route = Some(route);
        Ok(route)
    }
    fn slot(&self, id: SessionId) -> Option<usize> {
        self.sessions
            .iter()
            .position(|s| s.as_ref().is_some_and(|s| s.id == id))
    }
    fn session(&self, slot: usize) -> Result<&Session, String> {
        self.sessions
            .get(slot)
            .and_then(Option::as_ref)
            .ok_or_else(|| "No session".into())
    }
    pub fn extended_on(&self, remote: &Call, interface: usize) -> bool {
        self.sessions
            .iter()
            .flatten()
            .any(|s| s.interface == interface && &s.remote == remote && s.extended)
    }
    pub fn tx_info_limit(&self, slot: usize) -> Option<usize> {
        self.session(slot).ok().map(|s| s.tx_n1)
    }
    fn sync_slots(&mut self, selected: Option<usize>) {
        for (id, route, peer, snapshot) in self.inner.peers() {
            let slot = self
                .slot(id)
                .or(selected)
                .or_else(|| self.sessions.iter().position(Option::is_none))
                .expect("Admission requires a free slot");
            let session = self.sessions[slot].get_or_insert_with(|| Session {
                id,
                announced: false,
                incoming: selected.is_none(),
                interface: route.interface.0 as usize,
                remote: Call::from_address(peer),
                state: State::Connecting,
                extended: false,
                tx_acked: 0,
                tx_written: 0,
                buffered: 0,
                tx_n1: 0,
            });
            session.state = match snapshot.state {
                link::State::Negotiating => State::Negotiating,
                link::State::Closing => State::Disconnecting,
                link::State::Connected | link::State::Recovery => State::Connected,
                _ => State::Connecting,
            };
            session.extended = snapshot.rx.modulo == Modulo::Extended;
            session.tx_acked = snapshot.tx_acked;
            session.tx_written = snapshot.tx_written;
            session.buffered = snapshot.tx_buffered;
            session.tx_n1 = usize::from(snapshot.tx.n1);
        }
    }
    // Commands issued while dispatching events can observe a newer clock
    // sample than the remaining frames in this poll. Never roll back time.
    fn sample(&mut self, now: u64) {
        self.now = self.now.max(now);
        self.inner.set_time(self.now).expect("monotonic samples");
    }
    fn convert(&mut self, events: Vec<Radio>, selected: Option<usize>) -> Vec<Event> {
        self.sync_slots(selected);
        let mut out = Vec::new();
        let mut pending = std::collections::VecDeque::from(events);
        while let Some(event) = pending.pop_front() {
            match event {
                Radio::Tx(route, wire) => {
                    let interface = usize::from(route.interface.0);
                    if self.bindings[interface].route != Some(route) {
                        continue;
                    }
                    let extended = Frame::peek_destination(&wire)
                        .is_ok_and(|peer| self.extended_on(&peer, interface));
                    if let Ok(frame) = Frame::decode_with_mode(&wire, extended) {
                        out.push(Event::TransmitOn(interface, frame));
                    }
                }
                Radio::Connected(id) => {
                    if let Some(slot) = self.slot(id)
                        && let Some(s) = &mut self.sessions[slot]
                        && s.state == State::Connected
                    {
                        if s.announced {
                            out.push(Event::Restored(slot));
                        } else {
                            s.announced = true;
                            out.push(Event::Status(slot, format!("Connected to {}", s.remote)));
                            out.push(Event::Established(slot));
                        }
                    }
                }
                Radio::Closed(id) => {
                    if let Some(slot) = self.slot(id) {
                        let text = self.sessions[slot]
                            .take()
                            .map(|s| format!("Disconnected from {}", s.remote))
                            .unwrap_or_else(|| "Disconnected".into());
                        out.push(Event::Status(slot, text))
                    }
                }
                Radio::Data(id, 0xf0, data) => {
                    if let Some(slot) = self.slot(id) {
                        out.push(Event::Data(slot, data))
                    }
                }
                Radio::Reset(id) => {
                    if let Some(slot) = self.slot(id) {
                        out.push(Event::Diagnostic(slot, "Reset".into(), String::new()))
                    }
                }
                Radio::Negotiated(id, p) => {
                    if let Some(slot) = self.slot(id) {
                        out.push(Event::Diagnostic(
                            slot,
                            format!("XID N1={} K={}", p.n1, p.k),
                            String::new(),
                        ))
                    }
                }
                Radio::Fault(_, Some(id), e) => {
                    if let Some(slot) = self.slot(id) {
                        out.push(fault(slot, e))
                    }
                }
                // Connectionless and non-text payloads remain visible in the monitor.
                _ => {}
            }
        }
        out
    }
    pub fn connect_selected_on(
        &mut self,
        selected: usize,
        remote: Call,
        path: Vec<Call>,
        now: u64,
        interface: usize,
    ) -> Result<(usize, Vec<Event>), String> {
        if let Some(slot) = self.sessions.iter().position(|s| {
            s.as_ref()
                .is_some_and(|s| s.interface == interface && s.remote == remote)
        }) {
            return Ok((
                slot,
                vec![Event::Notice(
                    slot,
                    format!("Session with {remote} already exists"),
                )],
            ));
        }
        let slot = if selected < SESSIONS && self.sessions[selected].is_none() {
            selected
        } else {
            self.sessions
                .iter()
                .position(Option::is_none)
                .ok_or("No free session")?
        };
        let route = self.route(interface)?;
        let path = hops(&path);
        let mode = if self.modulo_128 {
            Modulo::Extended
        } else {
            Modulo::Eight
        };
        self.sample(now);
        let events = if self.autonegotiation {
            self.inner
                .connect_negotiated_via(route, remote.address(), path)
        } else {
            self.inner.connect_via(route, remote.address(), mode, path)
        }
        .map_err(error)?;
        let mut result = self.convert(events, Some(slot));
        result.push(Event::Status(slot, format!("Connecting to {remote}")));
        Ok((slot, result))
    }
    pub fn test_frame(
        &mut self,
        interface: usize,
        remote: &Call,
        path: &[Call],
        nonce: &[u8],
    ) -> Result<Frame, String> {
        let route = self.route(interface)?;
        let events = self
            .inner
            .test_via(route, remote.address(), nonce, hops(path))
            .map_err(error)?;
        match self.convert(events, None).pop() {
            Some(Event::TransmitOn(id, frame)) if id == interface => Ok(frame),
            _ => Err("AX.25 TEST unavailable".into()),
        }
    }
    pub fn broadcast(
        &mut self,
        interface: usize,
        remote: Call,
        path: Vec<Call>,
        data: &[u8],
        now: u64,
    ) -> Result<Vec<Event>, String> {
        let route = self.route(interface)?;
        self.sample(now);
        let events = self
            .inner
            .ui_via(route, remote.address(), 0xf0, data, hops(&path))
            .map_err(error)?;
        Ok(self.convert(events, None))
    }
    pub fn send(&mut self, slot: usize, data: &[u8], now: u64) -> Result<Vec<Event>, String> {
        let s = self.session(slot)?;
        if data.len() > MAX_SEND.saturating_sub(s.buffered) {
            return Err("TX queue full".into());
        }
        let id = s.id;
        self.sample(now);
        let events = self.inner.send(id, 0xf0, data).map_err(error)?;
        Ok(self.convert(events, None))
    }
    pub fn disconnect(&mut self, slot: usize, now: u64) -> Result<Vec<Event>, String> {
        let id = self.session(slot)?.id;
        self.sample(now);
        let events = self.inner.disconnect(id).map_err(error)?;
        Ok(self.convert(events, None))
    }
    // Only application admission policy is handled here. Invalid and unrelated
    // input still reaches the Engine decoder with its original control bytes.
    fn refusal(&self, route: Route, bytes: &[u8]) -> Option<Event> {
        let codec = Codec {
            modulo: Modulo::Eight,
            revision: Revision::September2017,
            max_info: 256,
        };
        let f = codec.decode(bytes).ok()?;
        if !matches!(f.body, Body::Sabm | Body::Sabme)
            || f.role != Role::Command
            || f.destination != self.local.address()
            || f.source == f.destination
            || f.path.iter().any(|h| !h.repeated)
        {
            return None;
        }
        let existing = self.inner.session(route, f.source).is_some();
        let full = self.sessions.iter().all(Option::is_some)
            || self
                .sessions
                .iter()
                .flatten()
                .filter(|s| s.incoming)
                .count()
                >= self.incoming_limit;
        if !(f.body == Body::Sabme && !self.modulo_128 || !existing && (!self.accept || full)) {
            return None;
        }
        let reply = upr_engine::ax25::Frame {
            source: f.destination,
            destination: f.source,
            path: f
                .path
                .into_iter()
                .rev()
                .map(|h| Hop {
                    repeated: false,
                    ..h
                })
                .collect(),
            body: Body::Dm,
            role: Role::Response,
            poll_final: f.poll_final,
        };
        let wire = codec.encode(&reply).ok()?;
        Some(Event::TransmitOn(
            usize::from(route.interface.0),
            Frame::decode(&wire).ok()?,
        ))
    }
    pub fn receive_raw_on(&mut self, bytes: &[u8], now: u64, interface: usize) -> Vec<Event> {
        let Ok(route) = self.route(interface) else {
            return vec![];
        };
        self.sample(now);
        if let Some(dm) = self.refusal(route, bytes) {
            return vec![dm];
        }
        let Ok(events) = self.inner.receive(route, bytes) else {
            return vec![];
        };
        self.convert(events, None)
    }
    #[cfg(test)]
    pub fn receive(&mut self, f: Frame, now: u64) -> Vec<Event> {
        self.receive_raw_on(&f.encode(), now, 0)
    }
    pub(crate) fn queued(&mut self, interface: usize, bytes: &[u8], record: u64) {
        if let Some(route) = self.bindings.get(interface).and_then(|b| b.route) {
            self.inner.queued(route, bytes, record);
        }
    }
    pub(crate) fn written(&mut self, interface: usize, through: u64, now: u64) {
        if let Some(route) = self.bindings.get(interface).and_then(|b| b.route) {
            self.sample(now);
            self.inner.written(route, through);
        }
    }
    pub fn tick(&mut self, now: u64) -> Vec<Event> {
        self.sample(now);
        let Ok(events) = self.inner.tick(self.now) else {
            return vec![];
        };
        self.convert(events, None)
    }
    pub fn interface_lost(&mut self, interface: usize) -> Vec<Event> {
        let Some(route) = self
            .bindings
            .get_mut(interface)
            .and_then(|b| b.route.take())
        else {
            return vec![];
        };
        let events = self.inner.detach(route).unwrap_or_default();
        self.convert(events, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn radio(name: &str) -> Engine {
        Engine::new(name.parse().unwrap())
    }
    fn wire(events: Vec<Event>, iface: usize) -> Frame {
        events
            .into_iter()
            .find_map(|e| {
                if let Event::TransmitOn(i, f) = e {
                    assert_eq!(i, iface);
                    Some(f)
                } else {
                    None
                }
            })
            .expect("on-air frame")
    }
    fn connect(a: &mut Engine, b: &mut Engine, i: usize) -> usize {
        let (slot, ev) = a
            .connect_selected_on(5, b.local.clone(), vec![], 1, i)
            .unwrap();
        let sabm = wire(ev, i);
        let ua = wire(b.receive_raw_on(&sabm.encode(), 2, i), i);
        let up = a.receive_raw_on(&ua.encode(), 3, i);
        assert!(
            up.iter()
                .any(|e| matches!(e,Event::Established(id) if *id==slot))
        );
        slot
    }

    #[test]
    fn late_ua_resets_link_without_a_second_session_or_greeting() {
        let mut a = radio("LOCAL");
        let mut b = radio("PEER");
        let (slot, events) = a
            .connect_selected_on(0, b.local.clone(), vec![], 0, 0)
            .unwrap();
        let sabm = wire(events, 0);
        let retry = wire(a.tick(5000), 0);
        assert_eq!(sabm.encode(), retry.encode());
        let ua = wire(b.receive(sabm, 9000), 0);
        assert!(
            a.receive(ua.clone(), 9000)
                .iter()
                .any(|e| matches!(e, Event::Established(_)))
        );
        let reset = wire(a.receive(ua, 11000), 0);
        assert_eq!(reset.control, 0x3f);
        let confirm = wire(b.receive(reset, 12000), 0);
        assert!(matches!(a.receive(confirm,13000).as_slice(),[Event::Restored(i)] if *i==slot));
        let (existing, events) = a
            .connect_selected_on(1, b.local.clone(), vec![], 14000, 0)
            .unwrap();
        assert_eq!(existing, slot);
        assert!(matches!(events.as_slice(),[Event::Notice(i,_)] if *i==slot));
        assert!(a.tick(19000).is_empty());
    }

    #[test]
    fn invalid_dm_role_is_diagnostic_only() {
        let mut a = radio("SP5ME");
        let mut b = radio("SR5DDD");
        let slot = connect(&mut a, &mut b, 0);
        // Destination C=1, source C=0, DM (response-only), F=0.
        let dm = [
            0xa6, 0xa0, 0x6a, 0x9a, 0x8a, 0x40, 0xe0, 0xa6, 0xa4, 0x6a, 0x88, 0x88, 0x88, 0x61,
            0x0f,
        ];
        let events = a.receive_raw_on(&dm, 4, 0);
        assert!(
            matches!(events.as_slice(),[Event::Diagnostic(id,summary,detail)] if *id==slot && summary=="InvalidRole · SR5DDD → SP5ME | DM | C/R=10 | P/F=0" && detail.contains("DecodeError"))
        );
        assert_eq!(a.sessions[slot].as_ref().unwrap().state, State::Connected);
    }

    #[test]
    fn broadcast_respects_route_without_allocating_a_session() {
        let mut a = radio("LOCAL");
        let out = a
            .broadcast(
                3,
                "CQ".parse().unwrap(),
                vec!["VIA".parse().unwrap()],
                b"CQ",
                0,
            )
            .unwrap();
        let ui = wire(out, 3);
        assert_eq!(ui.path, vec![("VIA".parse().unwrap(), false)]);
        assert_eq!(
            (ui.control, ui.pid, ui.info),
            (3, Some(0xf0), b"CQ".to_vec())
        );
        assert!(a.sessions.iter().all(Option::is_none));
    }

    #[test]
    fn auto_xid_keeps_local_paclen_distinct_from_receive_capacity() {
        let mut a = radio("LOCAL");
        a.modulo_128 = true;
        a.autonegotiation = true;
        a.paclen = 64;
        let mut b = radio("REMOTE");
        b.modulo_128 = true;
        let (slot, ev) = a
            .connect_selected_on(1, b.local.clone(), vec![], 0, 0)
            .unwrap();
        let xid = wire(ev, 0);
        assert_eq!(xid.control & 0xef, 0xaf);
        let answer = wire(b.receive(xid, 1), 0);
        let sabme = wire(a.receive(answer, 2), 0);
        let ua = wire(b.receive(sabme, 3), 0);
        a.receive(ua, 4);
        assert_eq!(a.tx_info_limit(slot), Some(64));
        let out = a.send(slot, &[1; 129], 5).unwrap();
        let lengths: Vec<_> = out
            .into_iter()
            .filter_map(|ev| {
                if let Event::TransmitOn(_, f) = ev {
                    Some(f.info.len())
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(lengths, [64, 64, 1]);
        let back = wire(b.send(0, &[2; 128], 6).unwrap(), 0);
        assert!(
            a.receive(back, 7)
                .iter()
                .any(|e| matches!(e,Event::Data(_,bytes) if bytes.len()==128))
        );
    }

    #[test]
    fn same_remote_on_two_tncs_and_reconnect() {
        let mut a = radio("LOCAL");
        let mut b = radio("REMOTE");
        a.set_port(0, 12);
        a.set_port(1, 2);
        let first = connect(&mut a, &mut b, 0);
        a.modulo_128 = true;
        b.modulo_128 = true;
        let second = connect(&mut a, &mut b, 1);
        assert_ne!(first, second);
        assert!(!a.extended_on(&b.local, 0));
        assert!(a.extended_on(&b.local, 1));
        assert!(matches!(a.interface_lost(0).as_slice(),[Event::Status(id,_)] if *id==first));
        assert!(a.send(first, b"expired", 4).is_err());
        let data = wire(a.send(second, b"ok", 4).unwrap(), 1);
        assert!(data.extended);
        let ev = b.receive_raw_on(&data.encode(), 5, 1);
        assert!(ev.iter().any(|e| matches!(e,Event::Data(_,d) if d==b"ok")));
        assert_eq!(a.sessions[second].as_ref().unwrap().buffered(), 2);
        let rr = wire(b.tick(3000), 1);
        a.receive_raw_on(&rr.encode(), 6, 1);
        let s = a.sessions[second].as_ref().unwrap();
        assert_eq!((s.buffered(), s.tx_acked), (0, 1));
        b.interface_lost(0);
        assert_eq!(connect(&mut a, &mut b, 0), first);
    }

    #[test]
    fn admission_rejects_before_ua_and_preserves_return_route() {
        let mut a = radio("LOCAL");
        let mut b = radio("REMOTE");
        b.incoming_limit = 0;
        let (_, events) = a
            .connect_selected_on(
                0,
                b.local.clone(),
                vec!["VIA1".parse().unwrap(), "VIA2".parse().unwrap()],
                7,
                0,
            )
            .unwrap();
        let mut req = wire(events, 0);
        assert!(b.receive(req.clone(), 8).is_empty());
        req.path.iter_mut().for_each(|hop| hop.1 = true);
        let dm = wire(b.receive(req, 9), 0);
        assert_eq!(dm.control, 0x1f);
        assert_eq!(dm.path[0], ("VIA2".parse().unwrap(), false));
        assert!(b.sessions.iter().all(Option::is_none));
    }

    #[test]
    fn tick_after_input_respects_timer_and_detach_cancels_retries() {
        let mut a = radio("LOCAL");
        let (_, events) = a
            .connect_selected_on(0, "PEER".parse().unwrap(), vec![], 10000, 0)
            .unwrap();
        let original = wire(events, 0);
        assert!(a.tick(14999).is_empty());
        assert_eq!(wire(a.tick(15000), 0).encode(), original.encode());
        a.interface_lost(0);
        assert!(a.tick(30000).is_empty());
    }
}
