// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 UltimatePR Station contributors. Adapted for UPR Engine.
pub mod auth;
pub mod automation;
pub mod ax25;
pub mod config;
pub mod digipeat;
pub mod i18n;
pub use upr_engine::kiss;
pub mod link;
mod mail_beacon;
pub mod mailbox;
pub mod mheard;
#[cfg(feature = "station")]
pub mod mqtt;
mod onboarding;
mod proxy;
pub mod statistics;
pub mod storage;
#[cfg(feature = "station")]
pub mod telegram;
pub mod transport;
mod update;
pub mod yapp;

#[cfg(test)]
pub(crate) fn test_temp_dir(prefix: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-tmp")
        .join(format!("{prefix}-{}", std::process::id()))
}

mod history;
mod http;
mod json;
#[cfg_attr(not(feature = "station"), path = "desktop_runtime.rs")]
pub mod runtime;
mod station;
pub mod station_events;
mod transfers;
pub mod web_config;
