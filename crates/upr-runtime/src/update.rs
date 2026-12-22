// SPDX-License-Identifier: GPL-3.0-only
use std::{
    sync::{Arc, OnceLock},
    time::Duration,
};

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const API: &str = "https://api.github.com/repos/SP5ME/Ultimate-Packet-Radio/releases/latest";

fn package(station: bool, os: &str, arch: &str) -> Option<&'static str> {
    Some(match (station, os, arch) {
        (true, "linux", "x86_64") => "upr-station-x86_64.tar.gz",
        (true, "linux", "aarch64") => "upr-station-aarch64.tar.gz",
        (true, "linux", "arm") if cfg!(target_abi = "eabihf") => "upr-station-armv7.tar.gz",
        (false, "windows", "x86_64") => "UPR-Terminal-Windows-x64-setup.exe",
        (false, "linux", "x86_64") => "upr-terminal-linux-amd64.deb",
        (false, "macos", "aarch64") => "UPR-Terminal-macOS-arm64.dmg",
        _ => return None,
    })
}

fn version(raw: &str) -> Option<[u32; 3]> {
    let mut parts = raw.split('.');
    let mut result = [0; 3];
    for n in &mut result {
        let part = parts.next()?;
        *n = part.parse().ok()?;
        if n.to_string() != part {
            return None;
        }
    }
    parts.next().is_none().then_some(result)
}

fn notice(body: &str, asset: Option<&str>) -> Option<String> {
    let release: serde_json::Value = serde_json::from_str(body).ok()?;
    if release["draft"] != false || release["prerelease"] != false {
        return None;
    }
    let tag = release["tag_name"].as_str()?;
    let latest = tag.strip_prefix('v')?;
    if version(latest)? <= version(CURRENT)? {
        return None;
    }
    let file = asset.filter(|name| {
        release["assets"].as_array().is_some_and(|files| {
            files
                .iter()
                .any(|a| a["name"] == *name && a["state"] == "uploaded")
        })
    });
    let mut id = [0; 8];
    getrandom::fill(&mut id).ok()?;
    Some(serde_json::json!({"current":CURRENT,"latest":latest,"file":file,"id":u64::from_ne_bytes(id).to_string()}).to_string())
}

fn check() -> Option<String> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(5)))
        .max_redirects(0)
        .build()
        .new_agent();
    let mut response = agent
        .get(API)
        .header("User-Agent", "Ultimate-Packet-Radio")
        .call()
        .ok()?;
    let body = response
        .body_mut()
        .with_config()
        .limit(512 * 1024)
        .read_to_string()
        .ok()?;
    notice(
        &body,
        package(
            cfg!(feature = "station"),
            std::env::consts::OS,
            std::env::consts::ARCH,
        ),
    )
}

#[derive(Default, Clone)]
pub struct Update(Arc<OnceLock<String>>);
impl Update {
    pub fn start(&self) {
        let result = self.0.clone();
        let _ = std::thread::Builder::new()
            .name("release-check".into())
            .spawn(move || {
                if let Some(value) = check() {
                    let _ = result.set(value);
                }
            });
    }
    pub fn snapshot(&self, enabled: bool) -> String {
        self.0
            .get()
            .filter(|_| enabled)
            .cloned()
            .unwrap_or_else(|| "null".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_and_matching_asset_only() {
        let file = package(true, "linux", "aarch64").unwrap();
        let mut r = serde_json::json!({"draft":false,"prerelease":false,"tag_name":"v999.10.0","assets":[{"name":file,"state":"uploaded"}]});
        assert!(notice(&r.to_string(), Some(file)).unwrap().contains(file));
        assert!(
            !notice(&r.to_string(), package(false, "windows", "x86_64"))
                .unwrap()
                .contains(file)
        );
        r["prerelease"] = true.into();
        assert!(notice(&r.to_string(), Some(file)).is_none());
        r["prerelease"] = false.into();
        for tag in [
            format!("v{CURRENT}"),
            "v0.0.0".into(),
            "v999.1.1/other".into(),
        ] {
            r["tag_name"] = tag.into();
            assert!(notice(&r.to_string(), Some(file)).is_none());
        }
        assert!(version("1.10.0") > version("1.9.9"));
    }
}
