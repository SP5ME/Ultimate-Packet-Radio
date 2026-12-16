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
        let mut packets = d.feed(&WIRE[..i]).collect::<Vec<_>>();
        packets.extend(d.feed(&WIRE[i..]));
        assert_eq!(packets.len(), 1);
        verify(packets.pop().unwrap().unwrap());
    }
    let mut d = Decoder::new(ToHost);
    let both = [WIRE, WIRE].concat();
    for size in [1, both.len()] {
        let mut count = 0;
        for chunk in both.chunks(size) {
            for p in d.feed(chunk) {
                verify(p.unwrap());
                count += 1;
            }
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
    assert_eq!(d.feed(&wire).collect::<Vec<_>>(), [Ok(packet)]);
    let wire = [
        192, 0, 65, 219, 1, 66, 192, 192, 0, 67, 192, 0, 219, 192, 0xf0, 220, 221, 192,
    ];
    assert_eq!(
        d.feed(&wire).collect::<Vec<_>>(),
        [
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
    let got = d.feed(&wire).collect::<Result<Vec<_>, _>>().unwrap();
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
    assert!(Decoder::new(ToHost).feed(&wire).next().is_none());
    assert_eq!(
        d.feed(&[192, 1, 192, 2, 1, 2, 192, 7, 9, 192, 255, 192])
            .collect::<Vec<_>>(),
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
    assert!(first.feed(&buf[..3]).next().is_none());
    c.write(WIRE).unwrap();
    let mut second = Decoder::new(ToHost);
    let mut packets = vec![];
    for _ in WIRE {
        assert_eq!(d.read(&mut buf), Ok(1));
        packets.extend(second.feed(&buf[..1]));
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
        first.feed(&buf[..n]).collect::<Vec<_>>(),
        [Ok(Packet {
            port: 0,
            command: Data(vec![42])
        })]
    );
    assert_eq!(d.read(&mut buf), Err(Io::Empty));
}
