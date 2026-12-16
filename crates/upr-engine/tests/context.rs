// SPDX-License-Identifier: GPL-3.0-only
//! AX-01 addresses with hand-built control fields (J/R §§3.12 and 4.3).
use upr_engine::ax25::{Codec, Error, Kind, Limits, Modulo, Revision, Role, Stage};
const HEADER: &[u8] = &[
    0x98, 0x9e, 0x86, 0x82, 0x98, 0x40, 0xe0, 0xa4, 0x8a, 0x9a, 0x9e, 0xa8, 0x8a, 0x61,
];
const CODEC: Codec = Codec {
    revision: Revision::September2017,
    modulo: Modulo::Eight,
    max_info: 256,
};
const LIMITS: Limits = Limits {
    frame: 64,
    n1: 1,
    ui: 2,
    control: 3,
};

#[test]
fn truncated_or_invalid_address_does_not_invent_control_or_role() {
    let ctx = CODEC.decode_with(&HEADER[..13], LIMITS).unwrap_err();
    assert_eq!(ctx.destination.unwrap().call(), "LOCAL");
    assert_eq!(
        (ctx.source, ctx.stage, ctx.cr),
        (None, Stage::Source, [Some(true), None])
    );
    let mut invalid = [HEADER, &[0x3f]].concat();
    invalid[13] |= 128;
    let ctx = CODEC.decode_with(&invalid, LIMITS).unwrap_err();
    assert_eq!(ctx.cr, [Some(true); 2]);
    assert_eq!(
        (ctx.error, ctx.role, ctx.kind, ctx.poll_final),
        (Error::InvalidRole, None, None, None)
    );
    invalid[13] = 0x60; // Missing EA, 3F could be part of a repeater.
    let ctx = CODEC.decode_with(&invalid, LIMITS).unwrap_err();
    assert_eq!((ctx.stage, ctx.control), (Stage::Path, [None; 2]));
}

#[test]
fn malformed_frames_retain_controls_and_only_known_pf() {
    let ext = Codec {
        modulo: Modulo::Extended,
        ..CODEC
    };
    for (tail, kind, pf, stage, reason) in [
        (
            &[0x3f, 0][..],
            Kind::Sabm,
            Some(true),
            Stage::Information,
            Error::UnexpectedInfo,
        ),
        (&[3], Kind::Ui, Some(false), Stage::Pid, Error::MissingPid),
        (
            &[0x10],
            Kind::Information,
            None,
            Stage::Control,
            Error::Truncated,
        ),
        (
            &[0x10, 0],
            Kind::Information,
            Some(false),
            Stage::Pid,
            Error::MissingPid,
        ),
        (
            &[0, 1, 0xf0, 1, 2],
            Kind::Information,
            Some(true),
            Stage::N1,
            Error::TooLong,
        ),
    ] {
        let wire = [HEADER, tail].concat();
        let ctx = ext.decode_with(&wire, LIMITS).unwrap_err();
        assert_eq!((ctx.stage, ctx.error), (stage, reason));
        assert_eq!(
            (ctx.destination.unwrap(), ctx.source.unwrap()),
            Codec::addresses(&wire).unwrap()
        );
        assert_eq!(
            (ctx.role, ctx.kind, ctx.poll_final),
            (Some(Role::Command), Some(kind), pf)
        );
        assert_eq!(ctx.control[0], Some(tail[0]));
        assert_eq!(
            ctx.control[1],
            if kind == Kind::Information {
                tail.get(1).copied()
            } else {
                None
            }
        );
    }
}

#[test]
fn directional_budgets_are_independent_and_symmetric() {
    for (control, budget, stage) in [
        (&[0, 0xf0][..], 1, Stage::N1),
        (&[3, 0xf0], 2, Stage::Ui),
        (&[0xe3], 3, Stage::ControlInfo),
        (&[0xaf], 3, Stage::ControlInfo),
    ] {
        let mut wire = [HEADER, control, &[42; 4][..budget]].concat();
        let exact = Limits {
            frame: wire.len(),
            ..LIMITS
        };
        let frame = CODEC.decode_with(&wire, exact).unwrap();
        assert_eq!(CODEC.encode_with(&frame, exact).unwrap(), wire);
        let short = Limits {
            frame: wire.len() - 1,
            ..LIMITS
        };
        assert_eq!(CODEC.encode_with(&frame, short), Err(Error::TooLong));
        let ctx = CODEC.decode_with(&wire, short).unwrap_err();
        assert_eq!((ctx.stage, ctx.destination), (Stage::Frame, None));
        wire.push(42);
        assert_eq!(CODEC.decode_with(&wire, LIMITS).unwrap_err().stage, stage);
        let frame = CODEC.decode(&wire).unwrap();
        assert_eq!(CODEC.encode_with(&frame, LIMITS), Err(Error::TooLong));
    }
}
