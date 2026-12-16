// SPDX-License-Identifier: GPL-3.0-only
//! Independent wire vectors from docs/TEST-VECTORS.md, September 2017 profile.
//! Neither side of a wire comparison calls the UPR codec to build expectations.
use upr_engine::{
    ax25::{Address, Modulo},
    link::*,
};

const A: Route = Route {
    interface: Interface(1),
    port: Port(0),
    generation: Generation(1),
};
const B: Route = Route {
    interface: Interface(2),
    ..A
};
const C: Route = Route { port: Port(1), ..A };
// Shifted LOCAL and REMOTE. Only source has EA. Set C on destination for commands.
const LOCAL: [u8; 6] = [0x98, 0x9e, 0x86, 0x82, 0x98, 0x40];
const REMOTE: [u8; 6] = [0xa4, 0x8a, 0x9a, 0x9e, 0xa8, 0x8a];
// PI 6 = 512 bits, PI 8 = 1 outstanding I.
const X: [u8; 28] = [
    0xbf, 0x82, 0x80, 0, 0x17, 2, 2, 0x21, 0, 3, 3, 0x82, 0xa4, 2, 6, 2, 2, 0, 8, 1, 1, 9, 2, 0x13,
    0x88, 10, 1, 10,
];

fn wire(outbound: bool, command: bool, tail: &[u8]) -> Vec<u8> {
    let (to, from) = if outbound {
        (REMOTE, LOCAL)
    } else {
        (LOCAL, REMOTE)
    };
    let (d, s) = if command { (0xe0, 0x61) } else { (0x60, 0xe1) };
    [&to[..], &[d], &from, &[s], tail].concat()
}

fn peer() -> Address {
    Address::new("REMOTE", 0).unwrap()
}

fn engine(cfg: Config) -> Engine {
    let mut e = Engine::new(Address::new("LOCAL", 0).unwrap());
    for r in [A, B, C] {
        e.attach(r, cfg).unwrap();
    }
    e
}

fn rx(e: &mut Engine, r: Route, command: bool, tail: &[u8]) -> Vec<Event> {
    e.receive(r, &wire(false, command, tail)).unwrap()
}

// Check route and exact number of transmitted frames as well as payload.
fn single(events: &[Event], r: Route) -> &[u8] {
    let mut frames = events.iter().filter_map(|ev| match ev {
        Event::Tx(route, b) => {
            assert_eq!(*route, r);
            Some(b.as_slice())
        }
        _ => None,
    });
    let bytes = frames.next().expect("expected transmission");
    assert!(frames.next().is_none());
    bytes
}

fn open(e: &mut Engine, r: Route, sabm: u8) -> SessionId {
    let events = rx(e, r, true, &[sabm]);
    assert_eq!(single(&events, r), wire(true, false, &[0x73]));
    let id = e.session(r, peer()).unwrap();
    assert_eq!(e.snapshot(id).unwrap().state, State::Connected);
    id
}

#[test]
fn comp001_disc_during_connection_returns_dm_and_keeps_attempt() {
    let mut e = engine(Config::default());
    let events = e.connect(A, peer()).unwrap();
    assert_eq!(single(&events, A), wire(true, true, &[0x3f]));
    let id = e.session(A, peer()).unwrap();
    e.tick(1).unwrap();
    assert_eq!(
        single(&rx(&mut e, A, true, &[0x53]), A),
        wire(true, false, &[0x1f])
    );
    assert_eq!(e.snapshot(id).unwrap().state, State::Connecting);
    rx(&mut e, A, false, &[0x73]);
    assert_eq!(e.snapshot(id).unwrap().state, State::Connected);
}

#[test]
fn comp002_xid_before_and_after_ua_and_other_routes() {
    for (r, after) in [(A, true), (A, false), (B, false), (C, false)] {
        let mut e = engine(Config::default());
        let xid = |e: &mut Engine| {
            let events = rx(e, r, true, &X);
            assert!(single(&events, r).starts_with(&wire(true, false, &[0xbf, 0x82, 0x80])));
        };
        if !after {
            xid(&mut e);
        }
        e.tick(1).unwrap();
        let id = open(&mut e, A, 0x3f);
        e.tick(2).unwrap();
        if after {
            xid(&mut e);
        }
        let snapshot = e.snapshot(id).unwrap();
        assert_eq!(snapshot.rx.n1, 256);
        if r == A {
            assert_eq!((snapshot.tx.n1, snapshot.tx.k), (64, 1));
        }
        e.tick(4).unwrap();
        let events = e.send(id, 0xf0, &[0x41; 128]).unwrap();
        let bytes = single(&events, A);
        assert_eq!(bytes[14] & !0x10, 0);
        assert_eq!(bytes[15], 0xf0);
        assert_eq!(bytes[16..], vec![0x41; if r == A { 64 } else { 128 }]);
    }
}

#[test]
fn comp003_responsive_busy_peer_uses_idle_timer_and_resumes() {
    let mut e = engine(Config::default());
    e.tick(1).unwrap();
    let id = open(&mut e, A, 0x3f);
    e.tick(4).unwrap();
    e.send(id, 0xf0, &[0x41; 128]).unwrap();
    e.tick(6).unwrap();
    rx(&mut e, A, false, &[0x25]);
    let mut now = 6;
    for _ in 0..11 {
        let s = e.snapshot(id).unwrap();
        assert!(s.peer_busy);
        assert_eq!(
            (s.va, s.vs, s.retries, s.state),
            (1, 1, 0, State::Connected)
        );
        assert!(e.tick(now + 179999).unwrap().is_empty());
        assert_eq!(
            single(&e.tick(now + 180000).unwrap(), A),
            wire(true, true, &[0x11])
        );
        now += 180001;
        e.tick(now).unwrap();
        rx(&mut e, A, false, &[0x35]);
    }
    assert!(e.send(id, 0xf0, b"B").unwrap().is_empty());
    let events = rx(&mut e, A, false, &[0x21]);
    assert_eq!(single(&events, A), wire(true, true, &[2, 0xf0, 0x42]));
}

#[test]
fn comp004_illegal_information_never_acknowledged_as_valid_command() {
    for ctrl in [0x3f, 0x53] {
        let mut e = engine(Config::default());
        e.tick(1).unwrap();
        if ctrl == 0x53 {
            open(&mut e, A, 0x3f);
            e.tick(2).unwrap();
        }
        let events = rx(&mut e, A, true, &[ctrl, 0x80, 0xf0, 0x41]);
        assert!(events.iter().any(|ev| matches!(ev, Event::Fault(..))));
        assert!(!events.contains(&Event::Tx(A, wire(true, false, &[0x73]))));
        if ctrl == 0x3f {
            assert!(e.session(A, peer()).is_none());
        }
    }
}

#[test]
fn comp005_test_command_echoes_information_and_poll() {
    let mut e = engine(Config::default());
    e.tick(1).unwrap();
    let id = open(&mut e, A, 0x3f);
    e.tick(2).unwrap();
    for ctrl in [0xf3, 0xe3] {
        let tail = [ctrl, 0x80, 0xf0, 0x41];
        assert_eq!(
            single(&rx(&mut e, A, true, &tail), A),
            wire(true, false, &tail)
        );
        let s = e.snapshot(id).unwrap();
        assert_eq!((s.vs, s.va, s.vr), (0, 0, 0));
    }
}

#[test]
fn comp006a_same_calls_independent_links() {
    let mut e = engine(Config::default());
    let first = open(&mut e, A, 0x3f);
    e.send(first, 0xf0, b"A").unwrap();
    let second = open(&mut e, B, 0x3f);
    assert_ne!(first, second);
    assert_eq!(e.snapshot(first).unwrap().vs, 1);
    assert_eq!(e.snapshot(second).unwrap().vs, 0);
}

#[test]
fn comp006b_extended_i_reassembles_one_payload() {
    let mut cfg = Config::default();
    cfg.params.modulo = Modulo::Extended;
    cfg.params.segment = true;
    let mut e = engine(cfg);
    let mut x = X;
    x[12] = 0xa8;
    assert_eq!(single(&rx(&mut e, A, true, &x), A)[14], 0xbf);
    e.tick(1).unwrap();
    let id = open(&mut e, A, 0x7f);
    e.tick(2).unwrap();
    let first = [&[0, 0, 8, 0x81, 0xf0][..], &[0x41; 254]].concat();
    let events = rx(&mut e, A, true, &first);
    assert!(!events.iter().any(|ev| matches!(ev, Event::Data(..))));
    assert_eq!(single(&events, A), wire(true, false, &[1, 2]));
    e.tick(3).unwrap();
    let events = rx(&mut e, A, true, &[2, 0, 8, 0, 0x42, 0x43, 0x44]);
    assert_eq!(single(&events, A), wire(true, false, &[1, 4]));
    let data: Vec<_> = events
        .into_iter()
        .filter(|ev| matches!(ev, Event::Data(..)))
        .collect();
    assert_eq!(
        data,
        [Event::Data(id, 0xf0, [&[0x41; 254][..], b"BCD"].concat())]
    );
}
