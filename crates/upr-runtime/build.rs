// SPDX-License-Identifier: GPL-3.0-only
//! Select product-specific sections while building, never in the browser.
use std::{env, fs, path::PathBuf};
fn main() {
    let station = env::var_os("CARGO_FEATURE_STATION").is_some();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for name in ["index.html", "app.js", "app.css"] {
        let path = format!("web/{name}");
        println!("cargo:rerun-if-changed={path}");
        let mut result = String::new();
        let mut selected = None;
        for line in fs::read_to_string(path).unwrap().lines() {
            match line {
                "@@station" => {
                    assert_eq!(selected, None);
                    selected = Some(true);
                }
                "@@terminal" => {
                    assert_eq!(selected, Some(true));
                    selected = Some(false);
                }
                "@@end" => {
                    assert_eq!(selected, Some(false));
                    selected = None;
                }
                _ if selected.is_none_or(|value| value == station) => {
                    result.push_str(line);
                    result.push('\n');
                }
                _ => {}
            }
        }
        assert_eq!(selected, None);
        if name == "app.js" {
            println!("cargo:rerun-if-changed=web/tnc.js");
            result = fs::read_to_string("web/tnc.js").unwrap() + "\n" + &result;
            println!("cargo:rerun-if-changed=web/onboarding.js");
            result.push_str(&fs::read_to_string("web/onboarding.js").unwrap());
        }
        fs::write(out.join(name), result).unwrap();
    }
}
