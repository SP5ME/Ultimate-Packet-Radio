// SPDX-License-Identifier: GPL-3.0-only
#[cfg(windows)]
mod audio;
#[cfg(any(windows, test))]
mod hdlc;
#[cfg(any(windows, test))]
mod modem;
#[cfg(windows)]
mod ptt;
#[cfg(windows)]
mod server;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    match server::run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("UPRtnc: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("UPRtnc prototype requires Windows.");
    std::process::ExitCode::FAILURE
}
