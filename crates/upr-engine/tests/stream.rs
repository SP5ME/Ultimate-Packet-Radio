// SPDX-License-Identifier: GPL-3.0-only
//! KISS §§2–4 and virtual stream acceptance cases.
use upr_engine::{
    ax25,
    kiss::{Command::*, Decoder, Direction::*, Error, Packet},
    transport::{Error as Io, pair},
};
const WIRE: &[u8] = &[
    0xc0, 0xdb, 0xdc, 0x98, 0x9e, 0x86, 0x82, 0x98, 0x40, 0xe0, 0xa4, 0x8a, 0x9a, 0x9e, 0xa8, 0x8a,
    0x61, 3, 240, 65, 0xdb, 0xdc, 0xdb, 0xdd, 0xc0,
];

// Collect only small, fixed test vectors. Production feed never queues events.
fn events(d: &mut Decoder, input: &[u8]) -> Vec<Result<Packet, Error>> {
    let mut out = Vec::new();
    d.feed(input, |event| out.push(event));
    out
}

fn verify(p: Packet) {
    assert_eq!(p.port, 12);
    assert_eq!(p.encode(ToTnc).unwrap(), WIRE);
    let Data(bytes) = p.command else { panic!() };
    let c = ax25::Codec {
        revision: ax25::Revision::September2017,
        modulo: ax25::Modulo::Eight,
        max_info: 256,
    };
    let f = c.decode(&bytes).unwrap();
    assert_eq!(f.source.call(), "REMOTE");
    assert_eq!(f.destination.call(), "LOCAL");
    assert_eq!(
        f.body,
        ax25::Body::Ui {
            pid: 240,
            info: &[65, 192, 219]
        }
    );
    let rebuilt = Packet {
        port: 12,
        command: Data(c.encode(&f).unwrap()),
    };
    assert_eq!(rebuilt.encode(ToHost).unwrap(), WIRE);
}
#[test]
fn int01_all_split_points_and_adjacent_packets() {
    for i in 0..=WIRE.len() {
        let mut d = Decoder::new(ToHost);
        let mut packets = events(&mut d, &WIRE[..i]);
        d.feed(&WIRE[i..], |event| packets.push(event));
        assert_eq!(packets.len(), 1);
        verify(packets.pop().unwrap().unwrap());
    }
    let mut d = Decoder::new(ToHost);
    let both = [WIRE, WIRE].concat();
    for size in [1, both.len()] {
        let mut count = 0;
        for chunk in both.chunks(size) {
            d.feed(chunk, |p| {
                verify(p.unwrap());
                count += 1;
            });
        }
        assert_eq!(count, 2);
    }
}

#[test]
fn k1_k2_transparency_and_errors() {
    let mut d = Decoder::new(ToHost);
    let wire = [192, 219, 220, 219, 220, 219, 221, 192];
    let packet = Packet {
        port: 12,
        command: Data(vec![192, 219]),
    };
    assert_eq!(packet.encode(ToTnc).unwrap(), wire);
    assert_eq!(events(&mut d, &wire), [Ok(packet)]);
    let wire = [
        192, 0, 65, 219, 1, 66, 192, 192, 0, 67, 192, 0, 219, 192, 0xf0, 220, 221, 192,
    ];
    assert_eq!(
        events(&mut d, &wire),
        [
            Err(Error::InvalidEscape(1)),
            Ok(Packet {
                port: 0,
                command: Data(vec![65, 66])
            }),
            Ok(Packet {
                port: 0,
                command: Data(vec![67])
            }),
            Err(Error::TruncatedEscape),
            Ok(Packet {
                port: 15,
                command: Data(vec![220, 221])
            })
        ]
    );
    assert_eq!(
        Packet {
            port: 16,
            command: Data(vec![])
        }
        .encode(ToHost),
        Err(Error::Port)
    );
}

#[test]
fn k3_parameters_direction_length_and_unknown_types() {
    let wire = [
        192, 1, 50, 192, 192, 2, 63, 192, 192, 3, 10, 192, 192, 5, 0, 192,
    ];
    let mut d = Decoder::new(ToTnc);
    let got = events(&mut d, &wire)
        .into_iter()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(got.len(), 4);
    for ((packet, command), bytes) in got
        .iter()
        .zip([TxDelay(50), Persistence(63), SlotTime(10), FullDuplex(0)])
        .zip(wire.chunks(4))
    {
        assert_eq!(packet.command, command);
        assert_eq!(packet.encode(ToTnc).unwrap(), bytes);
        assert_eq!(packet.encode(ToHost), Err(Error::Direction));
    }
    assert!(events(&mut Decoder::new(ToHost), &wire).is_empty());
    assert_eq!(
        events(&mut d, &[192, 1, 192, 2, 1, 2, 192, 7, 9, 192, 255, 192]),
        [Err(Error::Length), Err(Error::Length)]
    );
}

#[test]
fn vt01_atomic_overflow_isolation_and_reconnect() {
    let (a, b) = pair(4, 4).unwrap();
    let (c, d) = pair(64, 1).unwrap();
    a.write(&[192, 0, 219]).unwrap();
    assert_eq!(a.write(&[220, 192]), Err(Io::Full));
    let mut buf = [0; 64];
    let mut first = Decoder::new(ToHost);
    assert_eq!(b.read(&mut buf), Ok(3));
    assert!(events(&mut first, &buf[..3]).is_empty());
    c.write(WIRE).unwrap();
    let mut second = Decoder::new(ToHost);
    let mut packets = vec![];
    for _ in WIRE {
        assert_eq!(d.read(&mut buf), Ok(1));
        second.feed(&buf[..1], |event| packets.push(event));
    }
    assert_eq!(packets.len(), 1);
    verify(packets.pop().unwrap().unwrap());
    a.disconnect();
    assert_eq!(b.read(&mut buf), Err(Io::Disconnected));
    assert_eq!(a.write(WIRE), Err(Io::Disconnected));
    first.reset();
    let (tx, rx) = pair(64, 64).unwrap();
    tx.write(&[220, 192, 0, 42, 192]).unwrap();
    let n = rx.read(&mut buf).unwrap();
    assert_eq!(
        events(&mut first, &buf[..n]),
        [Ok(Packet {
            port: 0,
            command: Data(vec![42])
        })]
    );
    assert_eq!(d.read(&mut buf), Err(Io::Empty));
}

fn data(bytes: &[u8]) -> Result<Packet, Error> {
    Ok(Packet {
        port: 0,
        command: Data(bytes.to_vec()),
    })
}

#[test]
fn callback_return_does_not_skip_error_following_frame_or_partial_tail() {
    let mut d = Decoder::new(ToHost);
    let mut seen = 0;
    let mut errors = 0;
    d.feed(
        &[192, 0, 1, 192, 0, 219, 192, 0, 2, 192, 0, 3, 219],
        |event| {
            seen += 1;
            if seen == 1 {
                assert_eq!(event, data(&[1]));
                return;
            }
            if event.is_err() {
                assert_eq!(event, Err(Error::TruncatedEscape));
                errors += 1;
                return;
            }
            assert_eq!(event, data(&[2]));
        },
    );
    assert_eq!((seen, errors), (3, 1));
    assert_eq!(events(&mut d, &[220, 192]), [data(&[3, 192])]);
}

#[test]
fn invalid_escape_reports_suffix_and_preserves_frame_at_every_split() {
    let input = [192, 0, 1, 192, 0, 2, 219, 99, 3, 219, 221, 192, 0, 4, 192];
    for i in 0..=input.len() {
        let mut d = Decoder::new(ToHost);
        let mut got = events(&mut d, &input[..i]);
        got.extend(events(&mut d, &input[i..]));
        assert_eq!(
            got,
            [
                data(&[1]),
                Err(Error::InvalidEscape(99)),
                data(&[2, 3, 219]),
                data(&[4])
            ]
        );
    }
}

#[test]
fn overflow_on_one_interface_leaves_other_escape_intact() {
    let mut a = Decoder::with_limit(ToHost, 2);
    let mut b = Decoder::with_limit(ToHost, 2);
    assert!(events(&mut a, &[192, 0, 219]).is_empty());
    assert_eq!(
        events(&mut b, &[192, 0, 1, 2, 3, 192, 0, 4, 192]),
        [Err(Error::Overflow), data(&[4])]
    );
    assert_eq!(events(&mut a, &[221, 192]), [data(&[219])]);
}
