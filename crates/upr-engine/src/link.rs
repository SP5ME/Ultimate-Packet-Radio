// SPDX-License-Identifier: GPL-3.0-only
//! Synchronous AX.25. Supply monotonic milliseconds through tick, and drain each
//! returned batch in order before submitting subsequent events. No worker threads.
use crate::{
    ax25::{self, Address, Body, Codec, Frame, Limits, Modulo, Revision, Role, Supervisory},
    segment::{self, Reassembler, Unit},
    xid::{self, C5, Params},
};
use std::collections::VecDeque;
mod c4;
use Body::*;
use Role::*;
use State::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Interface(pub u16);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Port(pub u8);
#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub struct Generation(pub u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Route {
    pub interface: Interface,
    pub port: Port,
    pub generation: Generation,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SessionId(u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    Idle,
    Negotiating,
    Connecting,
    Connected,
    Recovery,
    FrameReject([u8; 3]),
    Closing,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Snapshot {
    pub state: State,
    pub vs: u8,
    pub va: u8,
    pub vr: u8,
    pub peer_busy: bool,
    pub tx: Params,
    pub rx: Params,
    pub retries: u8,
    /// Number of I frames cumulatively acknowledged since link establishment/reset.
    /// This does not count transport writes, duplicate acknowledgements or retries.
    pub tx_acked: u64,
    /// I frames written to the transport for the first time since link setup.
    pub tx_written: u64,
    /// Outstanding frames, pending fragments and not-yet-split application units.
    pub tx_pending: usize,
    /// Information octets queued or unacknowledged, including emitted C6 headers.
    pub tx_buffered: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub revision: Revision,
    /// Local receive capabilities. V2.0 disables C5, SREJ and C6.
    pub params: Params,
    pub t3: u64,
    pub tr210: u64,
    /// Maximum queued application units, independent of the transmit window.
    pub queue: usize,
    pub max_message: usize,
    /// Explicit agreement for connectionless segmentation, independent of XID.
    pub ui_segment: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            revision: Revision::September2017,
            params: Params {
                t1: 5000,
                srej: true,
                segment: false,
                ..Params::default()
            },
            t3: 180000,
            tr210: 30000,
            queue: 16,
            max_message: 65536,
            ui_segment: false,
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Configuration,
    Stale,
    Full,
    State,
    Clock,
    Size,
    Sequence,
    Timeout,
    Refused,
    Protocol,
    Decode(ax25::DecodeError),
    Encode(ax25::Error),
    Negotiation(xid::Error),
    Segment(segment::Error),
}
#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Tx(Route, Vec<u8>),
    Connected(SessionId),
    Closed(SessionId),
    Reset(SessionId),
    Data(SessionId, u8, Vec<u8>),
    Ui(Route, Address, u8, Vec<u8>),
    Test(Route, Address, Vec<u8>),
    Negotiated(SessionId, Params),
    Fault(Route, Option<SessionId>, Error),
}
type ResultSet = Result<Vec<Event>, Error>;
const MAX_ROUTES: usize = 32;
const MAX_PEERS: usize = 32;
/// Per-engine ceiling on retained payload across all sessions, including queues,
/// retransmission, C6 reassembly and SREJ gaps. Metadata has separate count bounds
/// (32 peers, 128 queue entries, 127 outstanding I frames and 128 fragments each).
/// Caller-owned event batches and device buffers are outside this allowance.
pub const PAYLOAD_BUDGET: usize = 8 * 1024 * 1024;
const MAX_FRAME: usize = 8300;
const UI_LIMIT: u16 = 256;

struct Binding {
    tx_limit: u16,
    route: Route,
    config: Option<Config>,
}
pub struct Engine {
    local: Address,
    now: u64,
    next: u64,
    routes: Vec<Binding>,
    peers: Vec<Peer>,
}
impl Engine {
    pub fn new(local: Address) -> Self {
        Self {
            local,
            now: 0,
            next: 0,
            routes: vec![],
            peers: vec![],
        }
    }
    /// A new transport must have a strictly greater generation on this interface/port.
    pub fn attach(&mut self, route: Route, mut config: Config) -> ResultSet {
        let p = &mut config.params;
        if route.port.0 > 15
            || self.local.ssid > 15
            || p.validate().is_err()
            || config.t3 == 0
            || config.tr210 == 0
            || !(1..=128).contains(&config.queue)
            || !(1..=65536).contains(&config.max_message)
        {
            return Err(Error::Configuration);
        }
        if config.revision == Revision::V20 {
            if p.modulo != Modulo::Eight || p.n1 > 256 || config.ui_segment {
                return Err(Error::Configuration);
            }
            p.srej = false;
            p.segment = false;
        }
        let binding = Binding {
            tx_limit: u16::MAX,
            route,
            config: Some(config),
        };
        if let Some(b) = self
            .routes
            .iter_mut()
            .find(|b| b.route.interface == route.interface && b.route.port == route.port)
        {
            if b.config.is_some() || route.generation <= b.route.generation {
                return Err(Error::Stale);
            }
            *b = binding;
        } else {
            if self.routes.len() >= MAX_ROUTES {
                return Err(Error::Full);
            }
            self.routes.push(binding);
        }
        Ok(vec![])
    }
    pub fn detach(&mut self, route: Route) -> ResultSet {
        let b = self
            .routes
            .iter_mut()
            .find(|b| b.route == route)
            .ok_or(Error::Stale)?;
        b.config.take().ok_or(Error::Stale)?;
        let mut events = vec![];
        self.peers.retain(|p| {
            if p.route != route {
                return true;
            }
            if p.s.state != Idle {
                events.push(Event::Closed(p.id))
            }
            false
        });
        Ok(events)
    }
    fn config(&self, r: Route) -> Result<Config, Error> {
        self.routes
            .iter()
            .find(|b| b.route == r)
            .and_then(|b| b.config)
            .ok_or(Error::Stale)
    }
    /// Bound outgoing I information independently from our advertised RX N1.
    /// Set on an attached route before creating any peer context.
    pub fn set_tx_limit(&mut self, r: Route, paclen: u16) -> Result<(), Error> {
        if paclen == 0 {
            return Err(Error::Configuration);
        }
        if self.peers.iter().any(|p| p.route == r) {
            return Err(Error::State);
        }
        let b = self
            .routes
            .iter_mut()
            .find(|b| b.route == r && b.config.is_some())
            .ok_or(Error::Stale)?;
        b.tx_limit = paclen;
        Ok(())
    }
    /// Current conservative charge, including headroom reserved for inbound frames.
    pub fn payload_charge(&self) -> usize {
        self.peers.iter().map(Peer::charge).sum()
    }
    fn index(&self, r: Route, remote: Address) -> Option<usize> {
        self.peers
            .iter()
            .position(|p| p.route == r && p.remote == remote)
    }
    pub fn session(&self, r: Route, remote: Address) -> Option<SessionId> {
        let p = &self.peers[self.index(r, remote)?];
        (p.s.state != Idle).then_some(p.id)
    }
    /// Current sessions for a local operator. Do not expose idle negotiation caches.
    pub fn peers(&self) -> impl Iterator<Item = (SessionId, Route, Address, Snapshot)> + '_ {
        self.peers
            .iter()
            .filter(|p| p.s.state != Idle)
            .map(|p| (p.id, p.route, p.remote, p.snapshot()))
    }
    pub fn snapshot(&self, id: SessionId) -> Option<Snapshot> {
        self.peers
            .iter()
            .find(|p| p.id == id && p.s.state != Idle)
            .map(Peer::snapshot)
    }
    fn create(&mut self, r: Route, remote: Address) -> Result<Peer, Error> {
        if remote == self.local {
            return Err(Error::Configuration);
        }
        self.new_peer(r, remote)
    }

    fn new_peer(&mut self, r: Route, remote: Address) -> Result<Peer, Error> {
        let binding = self
            .routes
            .iter()
            .find(|b| b.route == r)
            .ok_or(Error::Stale)?;
        let cfg = binding.config.ok_or(Error::Stale)?;
        if remote.ssid > 15 {
            return Err(Error::Configuration);
        }
        self.next = self.next.checked_add(1).ok_or(Error::Full)?;
        Ok(Peer::new(
            r,
            self.local,
            remote,
            SessionId(self.next),
            cfg,
            binding.tx_limit,
            self.now,
        ))
    }
    fn get_or_new(&mut self, r: Route, remote: Address) -> Result<usize, Error> {
        if let Some(i) = self.index(r, remote) {
            return Ok(i);
        }
        if self.peers.len() >= MAX_PEERS {
            return Err(Error::Full);
        }
        let p = self.create(r, remote)?;
        if p.charge() > PAYLOAD_BUDGET - self.payload_charge() {
            return Err(Error::Full);
        }
        self.peers.push(p);
        Ok(self.peers.len() - 1)
    }
    fn finish(&mut self, i: usize) -> Vec<Event> {
        let p = &mut self.peers[i];
        let out = std::mem::take(&mut p.out);
        if !p.keep() {
            self.peers.swap_remove(i);
        }
        out
    }
    pub fn connect(&mut self, r: Route, remote: Address) -> ResultSet {
        self.connect_mode(r, remote, self.config(r)?.params.modulo)
    }
    /// Select numbering per peer, without changing another session on the same port.
    pub fn connect_mode(&mut self, r: Route, remote: Address, mode: Modulo) -> ResultSet {
        self.connect_via(r, remote, mode, vec![])
    }
    fn validate_path(&self, r: Route, path: &[ax25::Hop]) -> Result<(), Error> {
        let max = if self.config(r)?.revision == Revision::July1998 {
            2
        } else {
            8
        };
        if path.len() > max || path.iter().any(|hop| hop.repeated || hop.address.ssid > 15) {
            return Err(Error::Configuration);
        }
        Ok(())
    }
    /// Keep the route for retries, data and disconnect. H bits start clear.
    pub fn connect_via(
        &mut self,
        r: Route,
        remote: Address,
        mode: Modulo,
        path: Vec<ax25::Hop>,
    ) -> ResultSet {
        self.validate_path(r, &path)?;
        if mode == Modulo::Extended && self.config(r)?.revision == Revision::V20 {
            return Err(Error::Configuration);
        }
        let i = self.get_or_new(r, remote)?;
        let p = &mut self.peers[i];
        if p.s.state != Idle {
            return Err(Error::State);
        }
        p.path = path.into_boxed_slice().into_vec();
        p.select_mode(mode);
        p.establish(self.now);
        Ok(self.finish(i))
    }
    /// R §6.3.2 alternative to post-UA negotiate(). On refusal or TM201
    /// exhaustion, attempt a basic connection with conservative v2.0 limits.
    pub fn connect_negotiated(&mut self, r: Route, remote: Address) -> ResultSet {
        self.connect_negotiated_via(r, remote, vec![])
    }
    pub fn connect_negotiated_via(
        &mut self,
        r: Route,
        remote: Address,
        path: Vec<ax25::Hop>,
    ) -> ResultSet {
        self.validate_path(r, &path)?;
        let cfg = self.config(r)?;
        if cfg.revision == Revision::V20 {
            return Err(Error::Configuration);
        }
        let i = self.get_or_new(r, remote)?;
        let p = &mut self.peers[i];
        if p.s.state != Idle {
            return Err(Error::State);
        }
        p.path = path.into_boxed_slice().into_vec();
        p.select_mode(cfg.params.modulo);
        let x = p.c5.start(self.now, p.s.rx).map_err(Error::Negotiation)?;
        p.s.state = Negotiating;
        p.cache_until = None;
        p.tx(Command, true, Xid(&x));
        Ok(self.finish(i))
    }
    /// For deferred input already associated with a session. Unlabelled
    /// on-air frames contain no session generation and must use receive().
    pub fn receive_for(&mut self, id: SessionId, r: Route, bytes: &[u8]) -> ResultSet {
        let p = self.active(id)?;
        if p.route != r || Codec::addresses(bytes) != Ok((p.local, p.remote)) {
            return Err(Error::Stale);
        }
        self.receive(r, bytes)
    }
    pub fn receive(&mut self, r: Route, bytes: &[u8]) -> ResultSet {
        let mut cfg = self.config(r)?;
        // Do not infer the length of I/S control from payload bytes.
        let modulo = Codec::addresses(bytes)
            .ok()
            .and_then(|(_, src)| self.index(r, src))
            .map_or(cfg.params.modulo, |i| {
                cfg = self.peers[i].cfg;
                self.peers[i].s.rx.modulo
            });
        let codec = Codec {
            revision: cfg.revision,
            modulo,
            max_info: cfg.params.n1,
        };
        let limits = Limits {
            frame: MAX_FRAME,
            n1: cfg.params.n1,
            ui: UI_LIMIT,
            control: 1024,
        };
        let f = match codec.decode_with(bytes, limits) {
            Ok(f) => f,
            Err(e) => {
                if e.destination == Some(self.local)
                    && let Some(src) = e.source
                    && let Some(i) = self.index(r, src)
                {
                    self.peers[i].malformed(e, self.now);
                    return Ok(self.finish(i));
                }
                return Ok(vec![Event::Fault(r, None, Error::Decode(e))]);
            }
        };
        if f.destination != self.local
            || f.source == self.local
            || f.path.iter().any(|h| !h.repeated)
        {
            return Ok(vec![]);
        }
        let i = self.get_or_new(r, f.source)?;
        self.peers[i].incoming(f, self.now);
        Ok(self.finish(i))
    }
    fn active(&mut self, id: SessionId) -> Result<&mut Peer, Error> {
        self.peers
            .iter_mut()
            .find(|p| p.id == id && p.s.state != Idle)
            .ok_or(Error::Stale)
    }
    pub fn disconnect(&mut self, id: SessionId) -> ResultSet {
        let now = self.now;
        let p = self.active(id)?;
        if p.s.state == Negotiating {
            p.close();
            let out = std::mem::take(&mut p.out);
            self.peers.retain(Peer::keep);
            return Ok(out);
        }
        if p.s.state == Closing {
            return Err(Error::State);
        }
        p.clear_link();
        p.s.state = Closing;
        p.tx(Command, true, Disc);
        p.arm(now);
        Ok(std::mem::take(&mut p.out))
    }
    pub fn busy(&mut self, id: SessionId, busy: bool) -> ResultSet {
        let p = self.active(id)?;
        if !p.up() {
            return Err(Error::State);
        }
        if p.busy != busy {
            p.busy = busy;
            p.status(Response, false);
        }
        Ok(std::mem::take(&mut p.out))
    }
    pub fn negotiate(&mut self, id: SessionId) -> ResultSet {
        let now = self.now;
        let p = self.active(id)?;
        if !p.up() || p.cfg.revision == Revision::V20 {
            return Err(Error::State);
        }
        let data = p.c5.start(now, p.s.rx).map_err(Error::Negotiation)?;
        p.tx(Command, true, Xid(&data));
        Ok(std::mem::take(&mut p.out))
    }
    pub fn send(&mut self, id: SessionId, pid: u8, info: &[u8]) -> ResultSet {
        let available = PAYLOAD_BUDGET - self.payload_charge();
        let now = self.now;
        let p = self.active(id)?;
        if !p.up() {
            return Err(Error::State);
        }
        if p.queue.len() >= p.cfg.queue {
            return Err(Error::Full);
        }
        if info.len() > p.cfg.max_message || matches!(pid, 8 | 255) {
            return Err(Error::Size);
        }
        if info.len() + C6_OVERHEAD > available {
            return Err(Error::Full);
        }
        p.queue.push_back((pid, info.to_vec(), 0));
        p.flush(now);
        Ok(std::mem::take(&mut p.out))
    }
    pub fn ui(&mut self, r: Route, remote: Address, pid: u8, info: &[u8]) -> ResultSet {
        self.ui_via(r, remote, pid, info, vec![])
    }
    pub fn ui_via(
        &mut self,
        r: Route,
        remote: Address,
        pid: u8,
        info: &[u8],
        path: Vec<ax25::Hop>,
    ) -> ResultSet {
        self.validate_path(r, &path)?;
        let mut p = self.create(r, remote)?;
        p.path = path;
        if info.len() > p.cfg.max_message
            || (!p.cfg.ui_segment && info.len() > usize::from(UI_LIMIT))
        {
            return Err(Error::Size);
        }
        for (pid, data) in segment::split(pid, info, UI_LIMIT.into()).map_err(Error::Segment)? {
            p.tx(Command, false, Ui { pid, info: &data });
        }
        Ok(p.out)
    }
    pub fn test(&mut self, r: Route, remote: Address, info: &[u8]) -> ResultSet {
        self.test_via(r, remote, info, vec![])
    }
    pub fn test_via(
        &mut self,
        r: Route,
        remote: Address,
        info: &[u8],
        path: Vec<ax25::Hop>,
    ) -> ResultSet {
        self.validate_path(r, &path)?;
        // A routed self-probe is a single TEST command, never a session.
        if remote == self.local && (path.is_empty() || path.iter().any(|h| h.address == self.local))
        {
            return Err(Error::Configuration);
        }
        let mut p = self.new_peer(r, remote)?;
        p.path = path;
        if p.cfg.revision == Revision::V20 || info.len() > 1024 {
            return Err(Error::Configuration);
        }
        p.tx(Command, true, Test(info));
        Ok(p.out)
    }
    /// Optional feedback for buffered transports. Supply the one-based FIFO
    /// record number for each queued Tx, before the next tick.
    pub fn queued(&mut self, route: Route, bytes: &[u8], record: u64) {
        let Ok((remote, source)) = Codec::addresses(bytes) else {
            return;
        };
        if source != self.local {
            return;
        }
        let Some(i) = self.index(route, remote) else {
            return;
        };
        let p = &mut self.peers[i];
        let codec = Codec {
            revision: p.cfg.revision,
            modulo: p.s.rx.modulo,
            max_info: p.s.tx.n1,
        };
        let Ok(f) = codec.decode(bytes) else { return };
        match (p.s.state, f.body) {
            (Connected | Recovery, Information { ns, .. }) => {
                let index = usize::from(p.distance(p.s.va, ns));
                if let Some((_, ticket, _)) = p.flight.get_mut(index) {
                    *ticket = record;
                }
            }
            (Connecting, Sabm | Sabme) | (Closing, Disc) | (FrameReject(_), Frmr(_)) => {
                p.control_write = record
            }
            (Recovery, Supervision { .. }) if f.role == Command && f.poll_final => {
                p.control_write = record
            }
            _ => {}
        }
    }

    /// The OS accepted records through this number. This is not an AX.25 ACK.
    pub fn written(&mut self, route: Route, through: u64) {
        for p in self.peers.iter_mut().filter(|p| p.route == route) {
            let waiting = p.waiting_write();
            if p.control_write <= through {
                p.control_write = 0;
            }
            for (_, ticket, first_written) in &mut p.flight {
                if *ticket != 0 && *ticket <= through {
                    if !*first_written {
                        p.s.tx_written = p.s.tx_written.saturating_add(1);
                        *first_written = true;
                    }
                    *ticket = 0;
                }
            }
            if waiting && !p.waiting_write() {
                p.arm(self.now);
            }
        }
    }

    /// Timestamp an input batch before processing available TNC bytes. Call
    /// tick(now) afterwards so an ACK read at T1 takes precedence over a retry.
    pub fn set_time(&mut self, now: u64) -> Result<(), Error> {
        if now < self.now {
            return Err(Error::Clock);
        }
        self.now = now;
        Ok(())
    }
    /// Expire each due timer once. No catch-up bursts after a suspended host.
    pub fn tick(&mut self, now: u64) -> ResultSet {
        self.set_time(now)?;
        let mut events = vec![];
        for p in &mut self.peers {
            p.tick(now);
            events.append(&mut p.out)
        }
        self.peers.retain(Peer::keep);
        Ok(events)
    }
}

// C6 has at most 128 fragments with one sequence octet each, plus original PID.
const C6_OVERHEAD: usize = 129;

struct Peer {
    tx_limit: u16,
    route: Route,
    local: Address,
    remote: Address,
    id: SessionId,
    cfg: Config,
    path: Vec<ax25::Hop>,
    s: Snapshot,
    busy: bool,
    reject: bool,
    // The oldest unacknowledged I is VA. New data never overwrites it.
    // Zero means the whole record has reached the stream (or synchronous output).
    flight: VecDeque<(Unit, u64, bool)>,
    control_write: u64,
    queue: VecDeque<(u8, Vec<u8>, usize)>,
    parts: VecDeque<Unit>,
    gaps: Vec<(u8, Unit)>,
    deadline: u64,
    ack_deadline: Option<u64>,
    ack_nr: Option<u8>,
    t1_started: Option<u64>,
    smoothed_rtt: Option<u64>,
    next_t1: u64,
    c5: C5,
    assembly: Reassembler,
    ui: Reassembler,
    cache_until: Option<u64>,
    out: Vec<Event>,
}
impl Peer {
    fn snapshot(&self) -> Snapshot {
        let tx_buffered = self
            .queue
            .iter()
            .map(|(_, b, offset)| b.len() - offset)
            .sum::<usize>()
            + self
                .parts
                .iter()
                .chain(self.flight.iter().map(|(unit, _, _)| unit))
                .map(|(_, b)| b.len())
                .sum::<usize>();
        Snapshot {
            tx_pending: self.queue.len() + self.parts.len() + self.flight.len(),
            tx_buffered,
            ..self.s
        }
    }
    fn charge(&self) -> usize {
        // Reserve both independent RX assemblies when enabled. The F0 cursor
        // can retain one partially consumed allocation at the queue head.
        let cfg = self.cfg;
        let buffers = 1 + usize::from(cfg.params.segment) + usize::from(cfg.ui_segment);
        let gaps = usize::from(cfg.params.k.min(64) - 1) * usize::from(cfg.params.n1);
        buffers * cfg.max_message
            + gaps
            + self.snapshot().tx_buffered
            + C6_OVERHEAD * self.queue.len()
    }
    fn select_mode(&mut self, mode: Modulo) {
        if self.s.rx.modulo != mode {
            let mut rx = self.cfg.params;
            rx.modulo = mode;
            if mode == Modulo::Eight {
                rx.k = rx.k.min(7)
            }
            self.s.rx = rx;
            self.s.tx = Self::initial_tx(rx, self.tx_limit);
            self.cache_until = None;
        }
    }
    fn initial_tx(rx: Params, tx_limit: u16) -> Params {
        Params {
            n1: 256.min(rx.n1).min(tx_limit),
            k: rx.k.min(4),
            srej: false,
            segment: false,
            ..rx
        }
    }
    fn new(
        route: Route,
        local: Address,
        remote: Address,
        id: SessionId,
        cfg: Config,
        tx_limit: u16,
        now: u64,
    ) -> Self {
        let rx = cfg.params;
        let tx = Self::initial_tx(rx, tx_limit);
        let make = || Reassembler::new(cfg.max_message, cfg.tr210);
        Self {
            tx_limit,
            route,
            local,
            remote,
            id,
            cfg,
            path: vec![],
            s: Snapshot {
                state: Idle,
                va: 0,
                vs: 0,
                vr: 0,
                peer_busy: false,
                retries: 0,
                tx_acked: 0,
                tx_written: 0,
                tx_pending: 0,
                tx_buffered: 0,
                tx,
                rx,
            },
            busy: false,
            reject: false,
            flight: VecDeque::new(),
            control_write: 0,
            queue: VecDeque::new(),
            parts: VecDeque::new(),
            gaps: vec![],
            deadline: now,
            ack_deadline: None,
            ack_nr: None,
            t1_started: None,
            smoothed_rtt: None,
            next_t1: 0,
            c5: C5::default(),
            assembly: make(),
            ui: make(),
            cache_until: None,
            out: vec![],
        }
    }
    fn keep(&self) -> bool {
        self.s.state != Idle || self.cache_until.is_some() || self.ui.deadline().is_some()
    }
    fn up(&self) -> bool {
        matches!(self.s.state, Connected | Recovery)
    }
    fn fault(&mut self, e: Error) {
        self.out.push(Event::Fault(
            self.route,
            (self.s.state != Idle).then_some(self.id),
            e,
        ))
    }
    fn tx(&mut self, role: Role, poll_final: bool, body: Body<'_>) {
        let codec = Codec {
            revision: self.cfg.revision,
            modulo: self.s.rx.modulo,
            max_info: self.s.tx.n1,
        };
        let limits = Limits {
            frame: MAX_FRAME,
            n1: self.s.tx.n1,
            ui: UI_LIMIT,
            control: 1024,
        };
        let f = Frame {
            destination: self.remote,
            source: self.local,
            path: self.path.clone(),
            role,
            poll_final,
            body,
        };
        match codec.encode_with(&f, limits) {
            Ok(wire) => self.out.push(Event::Tx(self.route, wire)),
            Err(e) => self.fault(Error::Encode(e)),
        }
    }
}
