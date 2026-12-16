// SPDX-License-Identifier: GPL-3.0-only
//! Two independent engines connected through a fragmented, in-memory KISS link.
use upr_engine::{
    ax25::{Address, Modulo},
    kiss::{Command, Decoder, Direction, Packet},
    link::{Config, Engine, Event, Generation, Interface, Port, Route, State},
    transport::{self, Endpoint},
};

pub const ROUTE: Route = Route {
    interface: Interface(1),
    port: Port(12),
    generation: Generation(1),
};

pub struct Node {
    pub engine: Engine,
    wire: Endpoint,
    decoder: Decoder,
}

impl Node {
    pub fn new(local: Address, wire: Endpoint, config: Config) -> Self {
        let mut engine = Engine::new(local);
        assert!(engine.attach(ROUTE, config).unwrap().is_empty());
        Self {
            engine,
            wire,
            decoder: Decoder::new(Direction::ToHost),
        }
    }

    fn emit(&self, events: Vec<Event>, delivered: &mut Vec<Event>) {
        for event in events {
            match event {
                Event::Tx(route, bytes) => {
                    assert_eq!(route, ROUTE);
                    let packet = Packet {
                        port: route.port.0,
                        command: Command::Data(bytes),
                    };
                    self.wire
                        .write(&packet.encode(Direction::ToTnc).unwrap())
                        .unwrap();
                }
                Event::Fault(..) => panic!("{event:?}"),
                other => delivered.push(other),
            }
        }
    }

    fn read(&mut self, delivered: &mut Vec<Event>) -> bool {
        let mut buf = [0; 64];
        let n = match self.wire.read(&mut buf) {
            Ok(n) => n,
            Err(transport::Error::Empty) => return false,
            Err(err) => panic!("{err:?}"),
        };
        let mut replies = Vec::new();
        self.decoder.feed(&buf[..n], |result| {
            let packet = result.unwrap();
            assert_eq!(packet.port, ROUTE.port.0);
            let Command::Data(bytes) = packet.command else {
                panic!("expected data")
            };
            replies.extend(self.engine.receive(ROUTE, &bytes).unwrap());
        });
        self.emit(replies, delivered);
        true
    }
}

/// Drive both directions until idle. Bound the work to catch accidental reply loops.
pub fn exchange(a: &mut Node, b: &mut Node, events: Vec<Event>) -> (Vec<Event>, Vec<Event>) {
    let (mut local, mut remote) = (Vec::new(), Vec::new());
    a.emit(events, &mut local);
    for _ in 0..65536 {
        let read_b = b.read(&mut remote);
        if !a.read(&mut local) && !read_b {
            return (local, remote);
        }
    }
    panic!("virtual link did not settle");
}

pub fn run() -> u8 {
    let alice = Address::new("ALICE", 0).unwrap();
    let bob = Address::new("BOB", 1).unwrap();
    let (left, right) = transport::pair(8192, 3).unwrap();
    let mut config = Config::default();
    config.params.modulo = Modulo::Extended;
    config.params.segment = true;
    let mut a = Node::new(alice, left, config);
    config.params.n1 = 64;
    let mut b = Node::new(bob, right, config);

    let events = a.engine.connect(ROUTE, bob).unwrap();
    let (at_a, at_b) = exchange(&mut a, &mut b, events);
    let aid = a.engine.session(ROUTE, bob).unwrap();
    let bid = b.engine.session(ROUTE, alice).unwrap();
    assert!(at_a.contains(&Event::Connected(aid)));
    assert!(at_b.contains(&Event::Connected(bid)));

    let events = a.engine.negotiate(aid).unwrap();
    exchange(&mut a, &mut b, events);
    let negotiated = a.engine.snapshot(aid).unwrap().tx;
    assert_eq!(negotiated.n1, 64);
    assert!(negotiated.segment);

    // Contains both KISS escape values and spans multiple I frames.
    let payload: Vec<u8> = (0..=255).collect();
    let events = a.engine.send(aid, 0xf0, &payload).unwrap();
    let (_, at_b) = exchange(&mut a, &mut b, events);
    assert_eq!(at_b, [Event::Data(bid, 0xf0, payload)]);
    let after = a.engine.snapshot(aid).unwrap();
    assert_eq!(after.state, State::Connected);
    assert_eq!(after.vs, after.va);
    assert!(after.vs > 1);

    let events = b.engine.send(bid, 0xf0, b"OK").unwrap();
    let (_, at_a) = exchange(&mut b, &mut a, events);
    assert_eq!(at_a, [Event::Data(aid, 0xf0, b"OK".to_vec())]);

    let events = a.engine.disconnect(aid).unwrap();
    let (at_a, at_b) = exchange(&mut a, &mut b, events);
    assert!(at_a.contains(&Event::Closed(aid)));
    assert!(at_b.contains(&Event::Closed(bid)));
    assert!(a.engine.snapshot(aid).is_none());
    assert!(b.engine.snapshot(bid).is_none());
    after.vs
}

#[cfg(not(test))]
fn main() {
    let count = std::env::args()
        .nth(1)
        .map(|s| s.parse::<usize>().expect("session count"))
        .unwrap_or(1);
    assert!(count > 0);
    let mut segments = 0;
    for _ in 0..count {
        segments = run();
    }
    println!(
        "sessions={count} modulo=128 tx_n1=64 bytes=256 segments={segments} reply=OK closed=true"
    );
}
