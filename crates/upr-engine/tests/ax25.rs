// SPDX-License-Identifier: GPL-3.0-only
//! Wire constants from AX.25 §§3.12, 4.3, 6.1 (V/J/R in docs/STANDARDS.md).
use upr_engine::ax25::{Body::*, Revision::*, Role::*, Supervisory::*, *};

const BASIC: Codec = Codec {
    revision: September2017,
    modulo: Modulo::Eight,
    max_info: 256,
};
const EXT: Codec = Codec {
    modulo: Modulo::Extended,
    ..BASIC
};
// LOCAL padded to six characters and shifted left. C=1, RR=11, SSID=0, EA=0.
// REMOTE is last, so its SSID byte has EA=1. No HDLC flags or FCS.
const HEADER: [u8; 14] = [
    0x98, 0x9e, 0x86, 0x82, 0x98, 0x40, 0xe0, 0xa4, 0x8a, 0x9a, 0x9e, 0xa8, 0x8a, 0x61,
];

fn frame(body: Body<'_>) -> Frame<'_> {
    Frame {
        destination: Address::new("LOCAL", 0).unwrap(),
        source: Address::new("REMOTE", 0).unwrap(),
        path: vec![],
        role: Command,
        poll_final: false,
        body,
    }
}
fn wire(role: Role, tail: &[u8]) -> Vec<u8> {
    let mut b = HEADER.to_vec();
    if role == Response {
        b[6] = 0x60;
        b[13] = 0xe1;
    }
    b.extend(tail);
    b
}
fn check(codec: Codec, role: Role, pf: bool, body: Body<'_>, tail: &[u8]) {
    let expected = Frame {
        role,
        poll_final: pf,
        ..frame(body)
    };
    let bytes = wire(role, tail);
    assert_eq!(codec.decode(&bytes).unwrap(), expected);
    assert_eq!(codec.encode(&expected).unwrap(), bytes);
}

#[test]
fn ax01_ui_and_u_controls() {
    for codec in [BASIC, EXT] {
        check(
            codec,
            Command,
            false,
            Ui {
                pid: 240,
                info: &[65, 192, 219],
            },
            &[3, 240, 65, 192, 219],
        );
        check(codec, Command, true, Sabm, &[0x3f]);
        check(codec, Command, true, Sabme, &[0x7f]);
        check(codec, Command, true, Disc, &[0x53]);
        check(codec, Response, true, Ua, &[0x73]);
        check(codec, Response, true, Dm, &[0x1f]);
        check(
            codec,
            Command,
            true,
            Test(&[128, 240, 65]),
            &[0xf3, 128, 240, 65],
        );
        check(codec, Response, false, Test(&[]), &[0xe3]);
        check(
            codec,
            Command,
            true,
            Xid(&[130, 128, 0, 0]),
            &[0xbf, 130, 128, 0, 0],
        );
        check(codec, Response, false, Frmr(&[1, 2, 3]), &[0x87, 1, 2, 3]);
    }
}

#[test]
fn ax02_i_and_s_controls() {
    check(
        BASIC,
        Command,
        true,
        Information {
            ns: 7,
            nr: 0,
            pid: 240,
            info: &[],
        },
        &[0x1e, 240],
    );
    check(
        EXT,
        Command,
        true,
        Information {
            ns: 127,
            nr: 0,
            pid: 240,
            info: &[],
        },
        &[0xfe, 1, 240],
    );
    check(
        BASIC,
        Command,
        false,
        Information {
            ns: 0,
            nr: 7,
            pid: 240,
            info: &[1],
        },
        &[0xe0, 240, 1],
    );
    check(
        EXT,
        Command,
        false,
        Information {
            ns: 0,
            nr: 127,
            pid: 240,
            info: &[1],
        },
        &[0, 0xfe, 240, 1],
    );
    for (kind, basic, ext) in [
        (Rr, 0x31, 1),
        (Rnr, 0x35, 5),
        (Rej, 0x39, 9),
        (Srej, 0x3d, 13),
    ] {
        let role = if kind == Srej { Response } else { Command };
        check(BASIC, role, true, Supervision { kind, nr: 1 }, &[basic]);
        check(EXT, role, true, Supervision { kind, nr: 1 }, &[ext, 3]);
    }
    check(
        EXT,
        Response,
        false,
        Supervision {
            kind: Srej,
            nr: 127,
        },
        &[13, 254],
    );
    check(
        BASIC,
        Response,
        false,
        Supervision { kind: Srej, nr: 0 },
        &[13],
    );
    for (codec, n) in [(BASIC, 8), (EXT, 128)] {
        for (ns, nr) in [(0, n), (n, 0)] {
            assert_eq!(
                codec.encode(&frame(Information {
                    ns,
                    nr,
                    pid: 0xf0,
                    info: &[]
                })),
                Err(Error::InvalidSequence)
            );
        }
    }
}

#[test]
fn ax03_route_boundaries_and_h_bit() {
    for (revision, max) in [(V20, 8), (July1998, 2), (September2017, 8)] {
        let codec = Codec { revision, ..BASIC };
        for n in [0, 2, 3, 8, 9] {
            let mut f = frame(Sabm);
            let mut bytes = HEADER.to_vec();
            if n > 0 {
                bytes[13] = 0x60;
            }
            for i in 0..n {
                f.path.push(Hop {
                    address: Address::new("D", 15).unwrap(),
                    repeated: i == 0,
                });
                bytes.extend([
                    0x88,
                    64,
                    64,
                    64,
                    64,
                    64,
                    if i == 0 {
                        0xfe
                    } else if i == n - 1 {
                        0x7f
                    } else {
                        0x7e
                    },
                ]);
            }
            bytes.push(0x2f);
            if n > max {
                assert_eq!(codec.encode(&f), Err(Error::TooManyHops));
                assert_eq!(codec.decode(&bytes), Err(Error::TooManyHops));
            } else {
                assert_eq!(codec.decode(&bytes).unwrap(), f);
                assert_eq!(codec.encode(&f).unwrap(), bytes);
            }
        }
    }
}

#[test]
fn malformed_addresses_and_missing_fields() {
    for (offset, bad) in [
        (0, 0x99),
        (0, 0x40),
        (1, 0x40),
        (2, 0x42),
        (6, 0xe1),
        (6, 0x60),
        (13, 0x60),
    ] {
        let mut b = wire(Command, &[3, 240]);
        b[offset] = bad;
        assert!(BASIC.decode(&b).is_err());
    }
    for n in 0..=HEADER.len() {
        assert_eq!(BASIC.decode(&HEADER[..n]), Err(Error::Truncated));
    }
    for control in [0, 3] {
        assert_eq!(
            BASIC.decode(&wire(Command, &[control])),
            Err(Error::MissingPid)
        );
    }
    for control in [0, 1] {
        assert_eq!(
            EXT.decode(&wire(Command, &[control])),
            Err(Error::Truncated)
        );
    }
    assert_eq!(
        EXT.decode(&wire(Command, &[0x11, 1])),
        Err(Error::Unsupported)
    );
    assert_eq!(
        BASIC.decode(&wire(Command, &[3, 0xff])),
        Err(Error::Unsupported)
    );
}

#[test]
fn comp004_no_information_on_link_commands_or_ack() {
    for (role, c) in [
        (Command, 0x3f),
        (Command, 0x7f),
        (Command, 0x53),
        (Response, 0x73),
        (Response, 0x1f),
        (Response, 0x01),
    ] {
        assert_eq!(
            BASIC.decode(&wire(role, &[c, 0x80, 0xf0, 65])),
            Err(Error::UnexpectedInfo)
        );
    }
}

#[test]
fn roles_profiles_and_info_limits() {
    let v = Codec {
        revision: V20,
        ..BASIC
    };
    for tail in [&[0x7f][..], &[0xbf], &[0xf3]] {
        assert_eq!(v.decode(&wire(Command, tail)), Err(Error::Unsupported));
    }
    assert_eq!(v.decode(&wire(Response, &[13])), Err(Error::Unsupported));
    for (role, control) in [(Command, 13), (Command, 0x73), (Response, 0x53)] {
        assert_eq!(
            BASIC.decode(&wire(role, &[control])),
            Err(Error::InvalidRole)
        );
    }
    check(
        Codec {
            revision: July1998,
            ..BASIC
        },
        Command,
        false,
        Supervision { kind: Srej, nr: 0 },
        &[13],
    );
    let limited = Codec {
        max_info: 2,
        ..BASIC
    };
    check(
        limited,
        Command,
        false,
        Ui {
            pid: 240,
            info: &[1, 2],
        },
        &[3, 240, 1, 2],
    );
    assert_eq!(
        limited.decode(&wire(Command, &[3, 240, 1, 2, 3])),
        Err(Error::TooLong)
    );
    assert_eq!(limited.encode(&frame(Test(&[0; 3]))), Err(Error::TooLong));
}

#[test]
fn every_sequence_pair_has_the_specified_bit_positions() {
    for (codec, limit) in [(BASIC, 8), (EXT, 128)] {
        for ns in 0..limit {
            for nr in 0..limit {
                for pf in [false, true] {
                    let body = Information {
                        ns,
                        nr,
                        pid: 0xf0,
                        info: &[],
                    };
                    let flag = u8::from(pf);
                    if limit == 8 {
                        check(
                            codec,
                            Command,
                            pf,
                            body,
                            &[32 * nr + 16 * flag + 2 * ns, 240],
                        );
                    } else {
                        check(codec, Command, pf, body, &[2 * ns, 2 * nr + flag, 240]);
                    }
                }
            }
        }
    }
}
