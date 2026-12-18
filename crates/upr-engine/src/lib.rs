// SPDX-License-Identifier: GPL-3.0-only
//! UPR AX.25 link engine, packet codecs and deterministic in-memory transport.
#![forbid(unsafe_code)]

pub mod ax25;
pub mod kiss;
pub mod link;
pub mod segment;
pub mod transport;
pub mod xid;
