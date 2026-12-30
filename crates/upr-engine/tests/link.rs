// SPDX-License-Identifier: GPL-3.0-only
//! C4/C5 boundaries. Hand-built commands from B to A, with no FCS.
use upr_engine::{
    ax25::{Address, Modulo, Revision},
    link::*,
    segment, xid,
};

const R: Route = Route {
    interface: Interface(0),
    port: Port(0),
    generation: Generation(1),
};
fn addr(name: &str) -> Address {
    Address::new(name, 0).unwrap()
}
fn engine(cfg: Config) -> Engine {
    let mut e = Engine::new(addr("A"));
    assert!(e.attach(R, cfg).unwrap().is_empty());
    e
}
fn wire(command: bool, tail: &[u8]) -> Vec<u8> {
    let mut bytes = vec![130, 64, 64, 64, 64, 64, 96, 132, 64, 64, 64, 64, 64, 97];
    bytes[if command { 6 } else { 13 }] |= 128;
    bytes.extend(tail);
    bytes
}
fn rx(e: &mut Engine, cmd: bool, tail: &[u8]) -> Vec<Event> {
    e.receive(R, &wire(cmd, tail)).unwrap()
}
fn tails(events: &[Event]) -> Vec<Vec<u8>> {
    events
        .iter()
        .filter_map(|ev| {
            if let Event::Tx(route, b) = ev {
                assert_eq!(*route, R);
                Some(b[14..].to_vec())
            } else {
                None
            }
        })
        .collect()
}
fn data(events: &[Event]) -> Vec<u8> {
    events
        .iter()
        .flat_map(|ev| match ev {
            Event::Data(_, 240, b) => b.as_slice(),
            _ => &[],
        })
        .copied()
        .collect()
}
fn open(cfg: Config) -> (Engine, SessionId) {
    let mut e = engine(cfg);
    rx(&mut e, true, &[63]);
    let id = e.session(R, addr("B")).unwrap();
    (e, id)
}

#[test]
fn generation_and_handle_reject_stale_work() {
    let (mut e, id) = open(Config::default());
    e.send(id, 240, b"old").unwrap();
    assert_eq!(e.detach(R), Ok(vec![Event::Closed(id)]));
    assert_eq!(e.attach(R, Config::default()), Err(Error::Stale));
    let new = Route {
        generation: Generation(2),
        ..R
    };
    e.attach(new, Config::default()).unwrap();
    e.receive(new, &wire(true, &[63])).unwrap();
    let current = e.session(new, addr("B")).unwrap();
    assert_ne!(id, current);
    assert_eq!(e.receive(R, &wire(true, &[83])), Err(Error::Stale));
    assert_eq!(e.send(id, 240, b"x"), Err(Error::Stale));
    assert_eq!(e.disconnect(id), Err(Error::Stale));
    assert!(e.tick(5000).unwrap().is_empty());
    assert_eq!(e.tick(4999), Err(Error::Clock));
    assert_eq!(e.snapshot(current).unwrap().state, State::Connected);
    rx_on_new(&mut e, new, current);
}
fn rx_on_new(e: &mut Engine, new: Route, current: SessionId) {
    e.receive(new, &wire(true, &[83])).unwrap();
    e.receive(new, &wire(true, &[63])).unwrap();
    assert_ne!(e.session(new, addr("B")), Some(current));
    assert_eq!(e.busy(current, true), Err(Error::Stale));
    assert_eq!(
        e.receive_for(current, new, &wire(true, &[83])),
        Err(Error::Stale)
    );
    assert!(e.session(new, addr("B")).is_some());
}
#[test]
fn bounded_routes_peers_and_queue() {
    let (mut e, id) = open(Config {
        queue: 1,
        max_message: 8,
        ..Config::default()
    });
    rx(&mut e, false, &[5]); // RNR
    assert_eq!(e.send(id, 240, &[0; 9]), Err(Error::Size));
    e.send(id, 240, &[1; 8]).unwrap();
    assert_eq!(e.send(id, 240, &[2]), Err(Error::Full));
    assert_eq!(tails(&rx(&mut e, false, &[1]))[0][2..], [1; 8]);
    for n in 1..32 {
        e.connect(R, addr(&format!("B{n}"))).unwrap();
        e.attach(
            Route {
                interface: Interface(n),
                ..R
            },
            Config::default(),
        )
        .unwrap();
    }
    assert_eq!(e.connect(R, addr("NEXT")), Err(Error::Full));
    assert_eq!(
        e.attach(
            Route {
                interface: Interface(32),
                ..R
            },
            Config::default()
        ),
        Err(Error::Full)
    );
    assert_eq!(e.detach(R).unwrap().len(), 32);
}

#[test]
fn peer_specific_modulo_and_simultaneous_open_close() {
    let mut e = engine(Config::default());
    e.connect(R, addr("B")).unwrap();
    let id = e.session(R, addr("B")).unwrap();
    assert_eq!(tails(&rx(&mut e, true, &[63])), [vec![115]]);
    rx(&mut e, false, &[115]);
    let mut c = wire(true, &[127]);
    c[7] = 134;
    assert_eq!(tails(&e.receive(R, &c).unwrap()), [vec![115]]);
    let other = e.session(R, addr("C")).unwrap();
    assert_eq!(e.snapshot(id).unwrap().rx.modulo, Modulo::Eight);
    assert_eq!(e.snapshot(other).unwrap().rx.modulo, Modulo::Extended);
    c.truncate(14);
    c.extend([0, 1, 240, 99]);
    let result = e.receive(R, &c).unwrap();
    assert_eq!(data(&result), [99]);
    assert_eq!(tails(&result), [vec![1, 3]]);
    e.disconnect(id).unwrap();
    assert_eq!(tails(&rx(&mut e, true, &[83])), [vec![115]]);
    rx(&mut e, false, &[115]);
    assert!(e.snapshot(id).is_none());
    assert_eq!(e.snapshot(other).unwrap().vr, 1);
}

#[test]
fn retries_exhaustion_and_reset() {
    let mut cfg = Config::default();
    cfg.params.n2 = 2;
    let mut e = engine(cfg);
    e.connect(R, addr("B")).unwrap();
    let id = e.session(R, addr("B")).unwrap();
    for t in [5000, 15250] {
        assert_eq!(tails(&e.tick(t).unwrap()), [vec![63]])
    }
    assert!(e.tick(25750).unwrap().contains(&Event::Closed(id)));
    rx(&mut e, true, &[63]);
    let id = e.session(R, addr("B")).unwrap();
    e.send(id, 240, b"x").unwrap();
    let ev = rx(&mut e, false, &[0x41]); // impossible NR=2
    assert!(ev.contains(&Event::Reset(id)));
    assert_eq!(tails(&ev), [vec![63]]);
    rx(&mut e, false, &[115]);
    assert_eq!(e.snapshot(id).unwrap().vs, 0);
    assert!(rx(&mut e, true, &[63]).contains(&Event::Reset(id)));
    e.disconnect(id).unwrap();
    assert_eq!(tails(&e.tick(30750).unwrap()), [vec![83]]);
    assert!(rx(&mut e, false, &[31]).contains(&Event::Closed(id)));
}

#[test]
fn lost_ack_duplicate_and_local_busy() {
    let (mut e, id) = open(Config::default());
    assert_eq!(tails(&e.busy(id, true).unwrap()), [vec![5]]);
    let frame = [16, 240, 65];
    let blocked = rx(&mut e, true, &frame);
    assert!(data(&blocked).is_empty());
    assert_eq!(tails(&blocked), [vec![21]]);
    assert_eq!(tails(&e.busy(id, false).unwrap()), [vec![1]]);
    assert_eq!(data(&rx(&mut e, true, &frame)), [65]);
    let duplicate = rx(&mut e, true, &frame);
    assert!(data(&duplicate).is_empty());
    assert_eq!(tails(&duplicate), [vec![49]]);
    e.send(id, 240, b"hi").unwrap();
    assert_eq!(tails(&e.tick(5000).unwrap()), [vec![49]]);
    assert_eq!(e.snapshot(id).unwrap().state, State::Recovery);
    assert!(rx(&mut e, false, &[49]).is_empty()); // ACK lost, final covers everything
    assert_eq!(e.snapshot(id).unwrap().va, 1);
}

#[test]
fn soundmodem_replay_recovers_out_of_order_frames_without_duplicate_delivery() {
    let (mut e, id) = open(Config::default());

    // The trace shows S1 arriving before S0, followed by repeated copies of
    // both frames. The receiver must request the missing prefix, deliver each
    // information octet once, and acknowledge the recovered sequence.
    let first = rx(&mut e, true, &[2, 240, b'B']);
    assert!(data(&first).is_empty());
    assert_eq!(tails(&first)[0][0] >> 5, 0); // REJ R0

    let second = rx(&mut e, true, &[0, 240, b'A']);
    assert_eq!(data(&second), [b'A']);

    let duplicate = rx(&mut e, true, &[0, 240, b'A']);
    assert!(data(&duplicate).is_empty());

    let recovered = rx(&mut e, true, &[2, 240, b'B']);
    assert_eq!(data(&recovered), [b'B']);
    assert_eq!(e.snapshot(id).unwrap().vr, 2);
}

#[test]
fn in_order_information_uses_one_delayed_cumulative_rr() {
    let (mut e, id) = open(Config::default());
    let mut first = vec![0, 240];
    first.extend([65; 64]);
    let mut second = vec![2, 240];
    second.extend([66; 64]);

    assert!(tails(&rx(&mut e, true, &first)).is_empty());
    assert!(tails(&rx(&mut e, true, &second)).is_empty());

    assert!(e.tick(2499).unwrap().is_empty());
    let ack = e.tick(2500).unwrap();
    assert_eq!(tails(&ack).len(), 1);
    assert_eq!(tails(&ack)[0][0] & 0x1f, 1);
    assert_eq!(tails(&ack)[0][0] >> 5, 2);
    assert_eq!(e.snapshot(id).unwrap().vr, 2);
}

#[test]
fn short_information_uses_one_delayed_cumulative_rr() {
    let (mut e, id) = open(Config::default());

    for (ns, byte) in [(0, 65), (1, 66)] {
        assert!(tails(&rx(&mut e, true, &[ns << 1, 240, byte])).is_empty());
    }

    assert!(e.tick(2499).unwrap().is_empty());
    let ack = e.tick(2500).unwrap();
    assert_eq!(tails(&ack), [vec![0x41]]);
    assert_eq!(e.snapshot(id).unwrap().vr, 2);
}

#[test]
fn one_rej_covers_multiple_out_of_order_frames_until_the_gap_is_filled() {
    let mut cfg = Config::default();
    cfg.params.srej = false;
    let (mut e, id) = open(cfg);
    let first = rx(&mut e, true, &[0, 240, 65]);
    assert_eq!(data(&first), [65]);

    let first_rej = rx(&mut e, true, &[4, 240, 67]);
    assert_eq!(tails(&first_rej), [vec![41]]);
    assert_eq!(e.snapshot(id).unwrap().vr, 1);

    let second_out_of_order = rx(&mut e, true, &[6, 240, 69]);
    assert!(tails(&second_out_of_order).is_empty());
    assert_eq!(e.snapshot(id).unwrap().vr, 1);

    let recovered = rx(&mut e, true, &[2, 240, 66]);
    assert_eq!(data(&recovered), [66]);
    assert_eq!(e.snapshot(id).unwrap().vr, 2);

    let final_frame = rx(&mut e, true, &[4, 240, 67]);
    assert_eq!(data(&final_frame), [67]);
    assert_eq!(e.snapshot(id).unwrap().vr, 3);
}

#[test]
fn rej_retransmits_only_the_unacknowledged_window() {
    let (mut e, id) = open(Config::default());
    let mut initial = Vec::new();
    for byte in 0..4u8 {
        initial.extend(tails(&e.send(id, 240, &[byte]).unwrap()));
    }
    assert_eq!(
        initial,
        [
            vec![0, 240, 0],
            vec![2, 240, 1],
            vec![4, 240, 2],
            vec![6, 240, 3],
        ]
    );

    let retransmit = tails(&rx(&mut e, false, &[0x29]));
    assert_eq!(
        retransmit,
        [vec![2, 240, 1], vec![4, 240, 2], vec![6, 240, 3],]
    );
    assert_eq!(e.snapshot(id).unwrap().tx_pending, 3);
}

#[test]
fn rej_recovers_a_missing_frame_across_modulo_eight_wrap() {
    let mut cfg = Config::default();
    cfg.params.srej = false;
    let (mut e, id) = open(cfg);

    for ns in 0..7u8 {
        assert_eq!(data(&rx(&mut e, true, &[ns << 1, 240, ns])), [ns]);
    }
    let reject = rx(&mut e, true, &[0, 240, 8]);
    assert_eq!(tails(&reject).len(), 1);
    assert_eq!(e.snapshot(id).unwrap().vr, 7);

    assert_eq!(data(&rx(&mut e, true, &[14, 240, 7])), [7]);
    assert_eq!(data(&rx(&mut e, true, &[0, 240, 8])), [8]);
    assert_eq!(e.snapshot(id).unwrap().vr, 1);
}

#[test]
fn receiver_accepts_a_full_modulo_eight_window_without_duplicate_delivery() {
    let mut cfg = Config::default();
    cfg.params.k = 7;
    cfg.params.srej = false;
    let (mut e, id) = open(cfg);
    let mut delivered = Vec::new();

    for ns in 0..7u8 {
        delivered.extend(data(&rx(&mut e, true, &[ns << 1, 240, ns])));
    }

    assert_eq!(delivered, (0..7u8).collect::<Vec<_>>());
    assert_eq!(e.snapshot(id).unwrap().vr, 7);
}

#[test]
fn rej_cancels_a_pending_delayed_rr() {
    let (mut e, id) = open(Config::default());
    let mut first = vec![0, 240];
    first.extend([65; 64]);

    assert!(tails(&rx(&mut e, true, &first)).is_empty());
    let reject = rx(&mut e, true, &[4, 240, 67]);
    assert_eq!(tails(&reject).len(), 1);
    assert_eq!(tails(&reject)[0][0] & 0x1f, 9);
    assert!(e.tick(2500).unwrap().is_empty());
    assert_eq!(e.snapshot(id).unwrap().vr, 1);
}
#[test]
fn rej_go_back_n_and_resume_at_window_edge() {
    let (mut e, id) = open(Config {
        revision: Revision::V20,
        ..Config::default()
    });
    assert_eq!(e.negotiate(id), Err(Error::State));
    for i in 0..4 {
        e.send(id, 240, &[i]).unwrap();
    }
    assert!(e.send(id, 240, &[4]).unwrap().is_empty());
    assert_eq!(
        tails(&rx(&mut e, false, &[0x49])),
        [vec![4, 240, 2], vec![6, 240, 3], vec![8, 240, 4]]
    );
    // V fig. 9: N(R)=0 is behind VA=2, VS=5, VR=0, Z set.
    assert_eq!(
        tails(&rx(&mut e, true, &[2, 240, 8])),
        [vec![0x87, 2, 10, 8]]
    );
    assert_eq!(tails(&rx(&mut e, true, &[0x11])), [vec![0x97, 2, 10, 8]]);
    assert_eq!(tails(&e.tick(5000).unwrap()), [vec![0x87, 2, 10, 8]]);
    assert_eq!(e.send(id, 240, b"x"), Err(Error::State));
    assert!(rx(&mut e, true, &[63]).contains(&Event::Reset(id)));
    assert_eq!(e.snapshot(id).unwrap().vs, 0);
}
#[test]
fn selective_retransmission_and_in_order_gap_delivery() {
    let (mut e, id) = open(Config::default());
    let command = tails(&e.negotiate(id).unwrap()).remove(0);
    rx(&mut e, false, &command);
    assert!(e.snapshot(id).unwrap().tx.srej);
    for i in 0..3 {
        e.send(id, 240, &[i]).unwrap();
    }
    assert_eq!(tails(&rx(&mut e, false, &[0x2d])), [vec![2, 240, 1]]);
    assert_eq!(e.snapshot(id).unwrap().va, 0);
    assert_eq!(tails(&rx(&mut e, false, &[0x3d])), [vec![2, 240, 1]]);
    assert_eq!(e.snapshot(id).unwrap().va, 1);
    let gap = rx(&mut e, true, &[0x62, 240, 66]);
    assert_eq!(tails(&gap), [vec![13]]);
    assert!(data(&gap).is_empty());
    assert!(data(&rx(&mut e, true, &[0x62, 240, 66])).is_empty());
    let complete = rx(&mut e, true, &[0x60, 240, 65]);
    assert_eq!(data(&complete), [65, 66]);
    assert_eq!(tails(&complete), [vec![65]]);
}

#[test]
fn selective_recovery_holds_multiple_gaps_until_the_prefix_is_complete() {
    let (mut e, id) = open(Config::default());
    let command = tails(&e.negotiate(id).unwrap()).remove(0);
    rx(&mut e, false, &command);
    assert!(e.snapshot(id).unwrap().tx.srej);

    let first_gap = rx(&mut e, true, &[4, 240, 67]);
    assert_eq!(tails(&first_gap), [vec![13]]);
    assert!(data(&first_gap).is_empty());

    let second_gap = rx(&mut e, true, &[6, 240, 68]);
    assert_eq!(tails(&second_gap), [vec![13]]);
    assert!(data(&second_gap).is_empty());

    let prefix = rx(&mut e, true, &[0, 240, 65]);
    assert_eq!(data(&prefix), [65]);
    assert_eq!(e.snapshot(id).unwrap().vr, 1);

    let complete = rx(&mut e, true, &[2, 240, 66]);
    assert_eq!(data(&complete), [66, 67, 68]);
    assert_eq!(e.snapshot(id).unwrap().vr, 4);
}
#[test]
fn queued_data_obeys_changed_directional_limits_and_port_isolation() {
    let (mut e, id) = open(Config::default());
    rx(&mut e, false, &[5]);
    e.send(id, 240, b"1234567").unwrap();
    let xid = [0xbf, 0x82, 0x80, 0, 7, 6, 2, 0, 24, 8, 1, 2];
    assert_eq!(tails(&rx(&mut e, true, &xid))[0][0], 0xbf);
    let s = e.snapshot(id).unwrap();
    assert_eq!((s.tx.n1, s.tx.k, s.rx.n1, s.rx.k), (3, 2, 256, 4));
    assert_eq!(
        tails(&rx(&mut e, false, &[1])),
        [vec![0, 240, 49, 50, 51], vec![2, 240, 52, 53, 54]]
    );
    assert_eq!(tails(&rx(&mut e, false, &[0x41])), [vec![4, 240, 55]]);
    let smaller = [0xbf, 0x82, 0x80, 0, 4, 6, 2, 0, 8];
    rx(&mut e, true, &smaller);
    assert_eq!(e.snapshot(id).unwrap().tx.n1, 1);
}
#[test]
fn negotiation_refused_or_timed_out_keeps_confirmed_limits() {
    for refused in [false, true] {
        let mut cfg = Config::default();
        cfg.params.n2 = 1;
        let (mut e, id) = open(cfg);
        let prior = e.snapshot(id).unwrap().tx;
        let cmd = e.negotiate(id).unwrap();
        assert!(e.send(id, 240, b"x").unwrap().is_empty());
        let ev = if refused {
            rx(&mut e, false, &[31])
        } else {
            assert_eq!(e.tick(5000).unwrap(), cmd);
            e.tick(10000).unwrap()
        };
        assert!(ev.iter().any(|e| matches!(
            e,
            Event::Fault(
                _,
                _,
                Error::Refused | Error::Negotiation(xid::Error::Timeout)
            )
        )));
        assert_eq!(tails(&ev), [vec![0, 240, 120]]);
        assert_eq!(e.snapshot(id).unwrap().tx, prior);
    }
}
#[test]
fn ui_and_i_reassembly_expire_independently() {
    let mut cfg = Config {
        ui_segment: true,
        tr210: 10,
        ..Config::default()
    };
    cfg.params.segment = true;
    let (mut e, id) = open(cfg);
    rx(&mut e, true, &[0, 8, 129, 240, 4]);
    e.tick(1).unwrap();
    rx(&mut e, true, &[3, 8, 129, 240, 6]);
    assert_eq!(
        e.tick(10).unwrap(),
        [Event::Fault(
            R,
            Some(id),
            Error::Segment(segment::Error::Timeout)
        )]
    );
    assert_eq!(
        rx(&mut e, true, &[3, 8, 0, 7]),
        [Event::Ui(R, addr("B"), 240, vec![6, 7])]
    );
    assert!(data(&rx(&mut e, true, &[2, 8, 0, 5])).is_empty());
    assert_eq!(tails(&e.ui(R, addr("B"), 240, &[0; 257]).unwrap()).len(), 2);
}

#[test]
fn pre_connection_xid_extended_and_v20_fallback() {
    let mut cfg = Config::default();
    cfg.params.modulo = Modulo::Extended;
    cfg.params.n2 = 1;
    for outcome in 0..3 {
        let mut e = engine(cfg);
        let xid = tails(&e.connect_negotiated(R, addr("B")).unwrap()).remove(0);
        let id = e.session(R, addr("B")).unwrap();
        assert_eq!(e.snapshot(id).unwrap().state, State::Negotiating);
        let ev = match outcome {
            0 => {
                let mut b = Engine::new(addr("B"));
                b.attach(R, Config::default()).unwrap();
                let offer = tails(
                    &b.receive(R, &{
                        let mut bytes = wire(true, &xid);
                        bytes[0] = 132;
                        bytes[7] = 130;
                        bytes
                    })
                    .unwrap(),
                )
                .remove(0);
                rx(&mut e, false, &offer)
            }
            1 => rx(&mut e, false, &[0x87, 0xbf, 0, 1]),
            _ => {
                assert_eq!(tails(&e.tick(5000).unwrap()), [xid]);
                e.tick(10000).unwrap()
            }
        };
        assert_eq!(tails(&ev), [vec![if outcome == 0 { 127 } else { 63 }]]);
        rx(&mut e, false, &[115]);
        let s = e.snapshot(id).unwrap();
        assert_eq!(s.state, State::Connected);
        assert_eq!(s.tx.modulo == Modulo::Extended, outcome == 0);
        if outcome != 0 {
            assert_eq!(e.negotiate(id), Err(Error::State))
        }
    }
}

#[test]
fn selective_recovery_across_wrap_without_duplicate_delivery() {
    let mut a = engine(Config::default());
    let mut b = Engine::new(addr("B"));
    b.attach(R, Config::default()).unwrap();
    let forward = |to: &mut Engine, batch: Vec<Event>| {
        batch
            .into_iter()
            .filter_map(|ev| {
                if let Event::Tx(_, bytes) = ev {
                    Some(bytes)
                } else {
                    None
                }
            })
            .flat_map(|bytes| to.receive(R, &bytes).unwrap())
            .collect::<Vec<_>>()
    };
    let open = forward(&mut b, a.connect_negotiated(R, addr("B")).unwrap());
    let syn = forward(&mut a, open);
    let ua = forward(&mut b, syn);
    forward(&mut a, ua);
    let id = a.session(R, addr("B")).unwrap();
    for n in 0..7 {
        let ack = forward(&mut b, a.send(id, 240, &[n]).unwrap());
        forward(&mut a, ack);
    }
    let lost = a.send(id, 240, &[7]).unwrap();
    let later = a.send(id, 240, &[8]).unwrap();
    let request = forward(&mut b, later);
    assert_eq!(tails(&request), [vec![0xed]]);
    let repeat = forward(&mut a, request);
    assert_eq!(repeat, lost);
    let recovered = forward(&mut b, lost);
    assert_eq!(data(&recovered), [7, 8]);
    forward(&mut a, recovered);
    assert_eq!(a.snapshot(id).unwrap().va, 1);
    assert!(data(&forward(&mut b, repeat)).is_empty());
}
#[test]
fn midflight_shrink_is_not_confirmed_or_applied_to_outstanding_frames() {
    let (mut e, id) = open(Config::default());
    let first = e.send(id, 240, b"payload").unwrap();
    let request = [0xbf, 0x82, 0x80, 0, 4, 6, 2, 0, 8];
    assert_eq!(
        rx(&mut e, true, &request),
        [Event::Fault(R, Some(id), Error::Refused)]
    );
    assert_eq!(e.snapshot(id).unwrap().tx.n1, 256);
    assert_eq!(rx(&mut e, false, &[9]), first);
    rx(&mut e, false, &[33]);
    assert_eq!(tails(&rx(&mut e, true, &request))[0][0], 0xbf);
    assert_eq!(e.snapshot(id).unwrap().tx.n1, 1);
}
#[test]
fn v20_rejects_illegal_disc_information_and_july_profile_keeps_poll_role() {
    let (mut e, id) = open(Config {
        revision: Revision::V20,
        ..Default::default()
    });
    assert_eq!(tails(&rx(&mut e, true, &[83, 1])), [vec![0x97, 83, 0, 5]]);
    assert_eq!(
        e.snapshot(id).unwrap().state,
        State::FrameReject([83, 0, 5])
    );
    let (mut e, id) = open(Config {
        revision: Revision::July1998,
        ..Default::default()
    });
    let ui = rx(&mut e, true, &[19, 240, 1]);
    assert!(ui.contains(&Event::Ui(R, addr("B"), 240, vec![1])));
    assert_eq!(tails(&ui), [vec![17]]);
    assert_eq!(e.snapshot(id).unwrap().vr, 0);
}

#[test]
fn shared_payload_budget_is_atomic_and_released_by_detach() {
    let cfg = Config {
        queue: 128,
        ..Config::default()
    };
    let (mut e, id) = open(cfg);
    let second = Route {
        interface: Interface(1),
        ..R
    };
    e.attach(second, cfg).unwrap();
    e.receive(second, &wire(true, &[63])).unwrap();
    let other = e.session(second, addr("B")).unwrap();
    rx(&mut e, false, &[5]);
    e.receive(second, &wire(false, &[5])).unwrap();
    let unit = [1; 65536];
    let mut accepted = 0;
    loop {
        let session = if accepted % 2 == 0 { id } else { other };
        let before = e.snapshot(session).unwrap();
        match e.send(session, 240, &unit) {
            Ok(out) => {
                assert!(out.is_empty());
                accepted += 1;
            }
            Err(Error::Full) => {
                assert_eq!(before, e.snapshot(session).unwrap());
                break;
            }
            err => panic!("{err:?}"),
        }
        assert!(e.payload_charge() <= PAYLOAD_BUDGET);
    }
    assert!(accepted > 0 && accepted < cfg.queue);
    assert_eq!(e.send(other, 240, &unit), Err(Error::Full));
    e.detach(R).unwrap();
    assert!(e.send(other, 240, &unit).unwrap().is_empty());
    e.detach(second).unwrap();
    assert_eq!(e.payload_charge(), 0);
}

#[test]
fn read_ack_at_t1_precedes_retry_and_duplicate_rr_does_not_count_twice() {
    let (mut e, id) = open(Config::default());
    e.set_time(50).unwrap();
    rx(&mut e, false, &[5]);
    assert!(e.send(id, 240, b"abc").unwrap().is_empty());
    let pending = e.snapshot(id).unwrap();
    assert_eq!(
        (pending.tx_pending, pending.tx_buffered, pending.tx_acked),
        (1, 3, 0)
    );
    assert_eq!(tails(&rx(&mut e, false, &[1])), [vec![0, 240, 97, 98, 99]]);
    assert_eq!(e.snapshot(id).unwrap().tx_acked, 0);
    e.set_time(5050).unwrap();
    assert_eq!(e.set_time(5049), Err(Error::Clock));
    rx(&mut e, false, &[0x21]);
    assert!(e.tick(5050).unwrap().is_empty());
    rx(&mut e, false, &[0x21]);
    let acknowledged = e.snapshot(id).unwrap();
    assert_eq!(
        (
            acknowledged.tx_pending,
            acknowledged.tx_buffered,
            acknowledged.tx_acked
        ),
        (0, 0, 1)
    );
    e.send(id, 240, b"more").unwrap();
    assert_eq!(tails(&e.tick(10050).unwrap()), [vec![0x11]]);
    assert_eq!(
        tails(&rx(&mut e, false, &[0x31])),
        [vec![2, 240, 109, 111, 114, 101]]
    );
    assert_eq!(e.snapshot(id).unwrap().tx_acked, 1);
    rx(&mut e, false, &[0x41]);
    assert_eq!(e.snapshot(id).unwrap().tx_acked, 2);
    rx(&mut e, true, &[63]);
    assert_eq!(e.snapshot(id).unwrap().tx_acked, 0);
}

#[test]
fn local_paclen_clamps_post_xid_tx_without_narrowing_rx() {
    let mut e = engine(Config::default());
    assert_eq!(e.set_tx_limit(R, 0), Err(Error::Configuration));
    e.set_tx_limit(R, 2).unwrap();
    rx(&mut e, true, &[63]);
    let id = e.session(R, addr("B")).unwrap();
    assert_eq!(e.set_tx_limit(R, 3), Err(Error::State));
    let xid = [0xbf, 0x82, 0x80, 0, 7, 6, 2, 8, 0, 8, 1, 1];
    rx(&mut e, true, &xid);
    let s = e.snapshot(id).unwrap();
    assert_eq!((s.tx.n1, s.rx.n1), (2, 256));
    assert_eq!(
        tails(&e.send(id, 240, b"abc").unwrap()),
        [vec![0, 240, 97, 98]]
    );
    assert_eq!(e.snapshot(id).unwrap().tx_buffered, 3);
    assert_eq!(tails(&rx(&mut e, false, &[0x21])), [vec![2, 240, 99]]);
    assert_eq!(e.snapshot(id).unwrap().tx_buffered, 1);
}

#[test]
fn digipeaters_survive_retries_and_invalid_paths_do_not_allocate_peers() {
    use upr_engine::ax25::Hop;
    let mut e = engine(Config::default());
    let h = Hop {
        address: addr("D"),
        repeated: false,
    };
    for path in [
        vec![Hop {
            repeated: true,
            ..h
        }],
        vec![h; 9],
    ] {
        assert_eq!(
            e.connect_via(R, addr("B"), Modulo::Eight, path),
            Err(Error::Configuration)
        );
        assert_eq!(e.payload_charge(), 0);
    }
    let initial = e.connect_via(R, addr("B"), Modulo::Eight, vec![h]).unwrap();
    let mut via = vec![136, 64, 64, 64, 64, 64, 97];
    assert_eq!(tails(&initial), [[&via[..], &[63]].concat()]);
    assert!(e.tick(9999).unwrap().is_empty());
    assert_eq!(e.tick(10000).unwrap(), initial);
    rx(&mut e, false, &[0x73]);
    let id = e.session(R, addr("B")).unwrap();
    via.extend([0, 240, 42]);
    assert_eq!(tails(&e.send(id, 240, &[42]).unwrap()), [via]);
}

#[test]
fn sabme_refusal_is_distinct_from_v20_fallback() {
    for reply in [0x1f, 0x97, 0x3f] {
        let mut e = engine(Config::default());
        let attempt = e.connect_mode(R, addr("B"), Modulo::Extended).unwrap();
        assert_eq!(tails(&attempt), [vec![0x7f]]);
        let id = e.session(R, addr("B")).unwrap();
        match reply {
            0x1f => {
                assert_eq!(rx(&mut e, false, &[reply]), [Event::Closed(id)]);
                assert!(e.tick(5000).unwrap().is_empty());
                continue;
            }
            0x97 => {
                assert_eq!(
                    tails(&rx(&mut e, false, &[reply, 0x7f, 0, 1])),
                    [vec![0x3f]]
                );
            }
            _ => {
                assert_eq!(tails(&rx(&mut e, true, &[reply])), [vec![0x73]]);
            }
        }
        let s = e.snapshot(id).unwrap();
        assert_eq!((s.state, s.rx.modulo), (State::Connecting, Modulo::Eight));
        assert_eq!(tails(&e.tick(5000).unwrap()), [vec![0x3f]]);
        assert_eq!(rx(&mut e, false, &[0x73]), [Event::Connected(id)]);
        assert_eq!(e.negotiate(id), Err(Error::State));
    }
}

#[test]
fn routed_poll_missing_ack_then_tnc_reconnect() {
    // At A, B reports that it still expects our first I frame.
    let mut e = engine(Config::default());
    let via = |cmd, tail: &[u8]| {
        let mut f = wire(cmd, &[]);
        f[13] &= !1;
        f.extend([136, 64, 64, 64, 64, 64, 225]); // D*, last address
        f.extend(tail);
        f
    };
    let tx = |events: &[Event]| {
        let mut frames = tails(events);
        assert_eq!(frames.len(), 1);
        let frame = frames.remove(0);
        assert_eq!(&frame[..7], &[136, 64, 64, 64, 64, 64, 97]);
        frame[7..].to_vec()
    };
    assert_eq!(tx(&e.receive(R, &via(true, &[0x3f])).unwrap()), [0x73]);
    let id = e.session(R, addr("B")).unwrap();
    assert_eq!(tx(&e.send(id, 240, b"x").unwrap()), [0, 240, b'x']);
    for t in [10000, 30250, 50750, 71500] {
        assert_eq!(tx(&e.tick(t).unwrap()), [0x11]);
    }
    // Crossed polls. Answer the peer, but wait for its Final before resending.
    assert_eq!(tx(&e.receive(R, &via(true, &[0x11])).unwrap()), [0x11]);
    assert_eq!(e.snapshot(id).unwrap().state, State::Recovery);
    assert_eq!(
        tx(&e.receive(R, &via(false, &[0x11])).unwrap()),
        [0, 240, b'x']
    );
    e.receive(R, &via(false, &[0x21])).unwrap();
    assert_eq!(e.snapshot(id).unwrap().va, 1);
    e.send(id, 240, b"y").unwrap();
    assert_eq!(e.detach(R).unwrap(), [Event::Closed(id)]);
    let next = Route {
        generation: Generation(2),
        ..R
    };
    e.attach(next, Config::default()).unwrap();
    let events = e.receive(next, &via(true, &[0x31])).unwrap();
    assert!(
        matches!(events.as_slice(),[Event::Tx(r,b)] if *r==next && b[21..]==[0x1f] && b[20]==97 && b[6]&128==0 && b[13]&128!=0)
    );
}

#[test]
fn recovery_exhaustion_sends_dm_without_final_before_close() {
    for revision in [Revision::July1998, Revision::September2017] {
        let mut cfg = Config {
            revision,
            ..Default::default()
        };
        cfg.params.n2 = 2;
        let (mut e, id) = open(cfg);
        e.send(id, 240, b"x").unwrap();
        let (second, exhausted) = if revision == Revision::September2017 {
            (15250, 25750)
        } else {
            (10000, 15000)
        };
        for t in [5000, second] {
            assert_eq!(tails(&e.tick(t).unwrap()), [vec![0x11]]);
        }
        let events = e.tick(exhausted).unwrap();
        assert!(
            matches!(events.as_slice(),[Event::Fault(_,_,Error::Timeout),Event::Tx(_,b),Event::Closed(closed)]
            if *closed==id && b[6]&128==0 && b[13]&128!=0 && b[14..]==[0x0f])
        );
        assert!(e.tick(exhausted + 5000).unwrap().is_empty());
    }
}

#[test]
fn t1_follows_oldest_unacknowledged_write_and_poll() {
    let (mut e, id) = open(Config::default());
    for (record, data) in [(2, b'a'), (4, b'b')] {
        let batch = e.send(id, 240, &[data]).unwrap();
        let [Event::Tx(_, bytes)] = batch.as_slice() else {
            panic!("expected I")
        };
        e.queued(R, bytes, record);
    }
    e.written(R, 1);
    assert!(e.tick(6000).unwrap().is_empty());
    e.written(R, 2);
    assert_eq!(e.snapshot(id).unwrap().va, 0);
    assert_eq!(e.snapshot(id).unwrap().tx_written, 1);
    rx(&mut e, false, &[0x21]);
    e.written(R, 3);
    assert!(e.tick(12000).unwrap().is_empty());
    e.written(R, 4);
    assert_eq!(e.snapshot(id).unwrap().tx_written, 2);
    assert!(e.tick(16999).unwrap().is_empty());
    let poll = e.tick(17000).unwrap();
    let [Event::Tx(_, bytes)] = poll.as_slice() else {
        panic!("expected poll")
    };
    e.queued(R, bytes, 5);
    assert!(e.tick(23000).unwrap().is_empty());
    e.written(R, 5);
    assert!(e.tick(33249).unwrap().is_empty());
    assert_eq!(tails(&e.tick(33250).unwrap()), [vec![0x11]]);
}

#[test]
fn queued_setup_does_not_suspend_another_peer_or_survive_detach() {
    let mut e = engine(Config::default());
    let first = e.connect(R, addr("B")).unwrap();
    let second = e.connect(R, addr("C")).unwrap();
    let [Event::Tx(_, bytes)] = second.as_slice() else {
        panic!("missing SABM")
    };
    e.queued(R, bytes, 2);
    e.written(R, 1);
    assert_eq!(e.tick(5000).unwrap(), first);
    e.detach(R).unwrap();
    let next = Route {
        generation: Generation(2),
        ..R
    };
    e.attach(next, Config::default()).unwrap();
    let new = e.connect(next, addr("C")).unwrap();
    let [Event::Tx(_, bytes)] = new.as_slice() else {
        panic!("missing SABM")
    };
    e.queued(next, bytes, 1);
    e.written(R, 2);
    assert!(e.tick(11000).unwrap().is_empty());
    e.written(next, 1);
    assert_eq!(e.tick(16000).unwrap(), new);
}

#[test]
fn first_ua_updates_t1_from_unambiguous_rtt() {
    let mut e = engine(Config::default());
    e.connect(R, addr("B")).unwrap();
    let id = e.session(R, addr("B")).unwrap();
    e.set_time(4000).unwrap();
    rx(&mut e, false, &[0x73]);
    e.send(id, 240, b"x").unwrap();
    // SRT = (7 * 5000 + 4000) / 8, T1 = 2 * SRT.
    assert!(e.tick(13749).unwrap().is_empty());
    assert_eq!(tails(&e.tick(13750).unwrap()), [vec![0x11]]);
}
