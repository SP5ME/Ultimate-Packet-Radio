// SPDX-License-Identifier: GPL-3.0-only
#[path = "../examples/virtual_session.rs"]
mod demo;

use demo::{Node, ROUTE, exchange};
use upr_engine::{
    ax25::{Address, Modulo},
    link::{Config, Event, State},
    transport,
};

#[test]
fn full_extended_session_over_fragmented_kiss() {
    assert_eq!(demo::run(), 5);
}

#[test]
fn both_sequence_spaces_wrap_without_duplicate_delivery() {
    for (mode, modulus) in [(Modulo::Eight, 8u16), (Modulo::Extended, 128)] {
        let local = Address::new("LOCAL", 1).unwrap();
        let remote = Address::new("REMOTE", 2).unwrap();
        let mut config = Config::default();
        config.params.modulo = mode;
        let (left, right) = transport::pair(4096, 1).unwrap();
        let mut a = Node::new(local, left, config);
        let mut b = Node::new(remote, right, config);
        let syn = a.engine.connect(ROUTE, remote).unwrap();
        exchange(&mut a, &mut b, syn);
        let aid = a.engine.session(ROUTE, remote).unwrap();
        let bid = b.engine.session(ROUTE, local).unwrap();
        for n in 0..modulus + 1 {
            let data = n.to_be_bytes();
            let tx = a.engine.send(aid, 0xf0, &data).unwrap();
            let (_, rx) = exchange(&mut a, &mut b, tx);
            assert_eq!(rx, [Event::Data(bid, 0xf0, data.to_vec())]);
        }
        let sender = a.engine.snapshot(aid).unwrap();
        assert_eq!((sender.vs, sender.va), (1, 1));
        assert_eq!(b.engine.snapshot(bid).unwrap().vr, 1);

        // Drop one complete I frame, then let T1 poll the receiver.
        let lost = a.engine.send(aid, 0xf0, b"lost").unwrap();
        assert!(matches!(lost.as_slice(), [Event::Tx(..)]));
        let poll = a.engine.tick(u64::from(sender.tx.t1)).unwrap();
        let (_, rx) = exchange(&mut a, &mut b, poll);
        assert_eq!(rx, [Event::Data(bid, 0xf0, b"lost".to_vec())]);
        let delayed_ack = b.engine.tick(u64::from(sender.tx.t1 / 2)).unwrap();
        exchange(&mut b, &mut a, delayed_ack);
        let recovered = a.engine.snapshot(aid).unwrap();
        assert_eq!(recovered.state, State::Connected);
        assert_eq!(recovered.va, 2);
        let fin = b.engine.disconnect(bid).unwrap();
        exchange(&mut b, &mut a, fin);
        assert!(a.engine.session(ROUTE, remote).is_none());
        assert!(b.engine.session(ROUTE, local).is_none());
    }
}
