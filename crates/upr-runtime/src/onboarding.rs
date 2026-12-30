// SPDX-License-Identifier: GPL-3.0-only
//! Profile-scoped onboarding state. Independent of browser storage and radio state.
use std::{fs, io, path::Path};

fn path(config: &Path) -> std::path::PathBuf {
    let mut name = config.file_name().unwrap_or_default().to_os_string();
    name.push(".onboarding");
    config.with_file_name(name)
}

pub fn load(config: &Path, configured: bool) -> Result<(String, String), String> {
    match fs::read_to_string(path(config)) {
        Ok(text) => {
            let (setup, tutorial) = text
                .trim()
                .split_once('\n')
                .ok_or("Invalid onboarding state")?;
            if !valid(setup) || !valid(tutorial) {
                return Err("Invalid onboarding state".into());
            }
            Ok((setup.into(), tutorial.into()))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let initial = if configured { "existing" } else { "pending" };
            Ok((initial.into(), initial.into()))
        }
        Err(e) => Err(e.to_string()),
    }
}

/// Capture first-run status before a wizard saves the station callsign.
pub fn initialize(config: &Path, configured: bool) -> Result<(), String> {
    if !configured && !path(config).exists() {
        crate::storage::write_atomic(&path(config), b"pending\npending\n")
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn valid(value: &str) -> bool {
    matches!(value, "pending" | "completed" | "skipped" | "existing")
}

pub fn save(config: &Path, configured: bool, stage: &str, status: &str) -> Result<(), String> {
    if !matches!(status, "completed" | "skipped") {
        return Err("Invalid onboarding status".into());
    }
    let (mut setup, mut tutorial) = load(config, configured)?;
    match stage {
        "setup" => {
            setup = status.into();
            if tutorial == "existing" {
                tutorial = "pending".into();
            }
        }
        "tutorial" => tutorial = status.into(),
        _ => return Err("Invalid onboarding stage".into()),
    }
    crate::storage::write_atomic(&path(config), format!("{setup}\n{tutorial}\n").as_bytes())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_existing_skip_and_complete_survive_reload() {
        let root = crate::test_temp_dir("onboarding");
        fs::create_dir_all(&root).unwrap();
        let config = root.join("station.conf");
        let _ = fs::remove_file(path(&config));
        assert_eq!(
            load(&config, false).unwrap(),
            ("pending".into(), "pending".into())
        );
        assert_eq!(
            load(&config, true).unwrap(),
            ("existing".into(), "existing".into())
        );
        save(&config, false, "setup", "skipped").unwrap();
        assert_eq!(
            load(&config, true).unwrap(),
            ("skipped".into(), "pending".into())
        );
        save(&config, true, "tutorial", "skipped").unwrap();
        save(&config, true, "setup", "completed").unwrap();
        assert_eq!(
            load(&config, false).unwrap(),
            ("completed".into(), "skipped".into())
        );
        assert!(save(&config, false, "unknown", "completed").is_err());
        assert!(save(&config, false, "setup", "unknown").is_err());
        fs::write(path(&config), "broken").unwrap();
        assert!(load(&config, false).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
