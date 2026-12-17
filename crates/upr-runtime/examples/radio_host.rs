// SPDX-License-Identifier: GPL-3.0-only
//! Headless host for the same runtime used by the desktop webview in CI.
use upr_runtime::runtime::{RuntimeOptions, start};
fn main() -> Result<(), String> {
    let options = RuntimeOptions {
        config: "data/station.conf".into(),
        web_config: "data/web.conf".into(),
        web_config_explicit: true,
        token_override: Some(std::env::var("STATION_TOKEN").map_err(|e| e.to_string())?),
        #[cfg(feature = "station")]
        address: "127.0.0.1:0".into(),
        #[cfg(feature = "station")]
        install_signals: false,
    };
    #[cfg(feature = "station")]
    let host = start(options)?;
    #[cfg(not(feature = "station"))]
    let host = start(options, None)?;
    println!("UPR radio: http://{}", host.address);
    host.wait()
}
