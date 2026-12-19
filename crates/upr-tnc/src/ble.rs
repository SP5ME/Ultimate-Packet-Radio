// SPDX-License-Identifier: GPL-3.0-only
//! Native or Bleak helper. Only the helper owns GATT. The engine sees a byte stream.
use std::{
    io::{self, ErrorKind, Read, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError},
    thread,
    time::Duration,
};

const BRIDGE: &str = include_str!("../../../scripts/ble/bridge.py");
const BLOCK: usize = 1024;

struct Helper(Child);

impl Drop for Helper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Ble {
    helper: Helper,
    reason: Receiver<String>,
    incoming: Receiver<Vec<u8>>,
    outgoing: SyncSender<Vec<u8>>,
    buffer: io::Cursor<Vec<u8>>,
}

fn lost() -> io::Error {
    io::Error::new(ErrorKind::BrokenPipe, "BLE stream lost")
}

fn receive(mut pipe: ChildStdout, ready: SyncSender<bool>, output: SyncSender<Vec<u8>>) {
    let mut status = [0];
    if pipe.read_exact(&mut status).is_err() || status != *b"R" {
        let _ = ready.send(false);
        return;
    }
    if ready.send(true).is_err() {
        return;
    }
    // Backpressure propagates through the pipe to the bounded notification
    // queue. The helper disconnects rather than silently dropping bytes.
    let mut bytes = [0; BLOCK];
    while let Ok(n) = pipe.read(&mut bytes) {
        if n == 0 || output.send(bytes[..n].to_vec()).is_err() {
            break;
        }
    }
}

fn transmit(mut pipe: ChildStdin, input: Receiver<Vec<u8>>) {
    for chunk in input {
        if pipe.write_all(&chunk).is_err() {
            break;
        }
    }
}

// Use only the bundled sibling or an explicit absolute override. Never search
// the current directory or let a radio configuration select an executable.
fn native() -> io::Result<Command> {
    let path = match std::env::var_os("UPR_BLE_NATIVE") {
        Some(path) => std::path::PathBuf::from(path),
        None => std::env::current_exe()?.with_file_name(if cfg!(windows) {
            "upr-ble.exe"
        } else {
            "upr-ble"
        }),
    };
    if !path.is_absolute() {
        return Err(ErrorKind::InvalidInput.into());
    }
    let command = Command::new(path);
    #[cfg(windows)]
    let command = {
        let mut command = command;
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
        command
    };
    Ok(command)
}

/// A single comma-free field in the existing interface format.
fn inline(profile: &str) -> Option<String> {
    let hex = profile.strip_prefix("gatt:")?;
    if !(2..=8192).contains(&hex.len()) || hex.len() % 2 != 0 || !hex.is_ascii() {
        return None;
    }
    let bytes = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let data = String::from_utf8(bytes).ok()?;
    (data.starts_with('{') && data.ends_with('}') && !data.contains('\0')).then_some(data)
}

pub fn valid_endpoint(profile: &str) -> bool {
    !profile.chars().any(char::is_control)
        && (std::path::Path::new(profile).is_absolute() || inline(profile).is_some())
}

/// Keep a single native watcher alive between authenticated UI polls.
/// The helper also exits on stdin EOF or after eight seconds without polls.
pub struct Scanner {
    helper: Helper,
    snapshots: Receiver<io::Result<String>>,
}

impl Scanner {
    pub fn start() -> io::Result<Self> {
        use io::{BufRead, BufReader};
        let mut helper = Helper(
            native()?
                .arg("--watch")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()?,
        );
        let mut output = BufReader::new(helper.0.stdout.take().ok_or_else(lost)?);
        let (tx, snapshots) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("ble-watch".into())
            .spawn(move || {
                loop {
                    let mut line = String::new();
                    let result = output.by_ref().take(262145).read_line(&mut line);
                    if !matches!(result, Ok(1..=262144)) {
                        let _ = tx.send(Err(io::Error::other(
                            "BLE scanner stopped or exceeded result limit",
                        )));
                        break;
                    }
                    if let Some(reason) = line.strip_prefix('!') {
                        let _ = tx.send(Err(io::Error::other(reason.trim().to_owned())));
                        break;
                    }
                    if tx.send(Ok(line)).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self { helper, snapshots })
    }

    pub fn poll(&mut self) -> io::Result<String> {
        self.helper
            .0
            .stdin
            .as_mut()
            .ok_or_else(lost)?
            .write_all(b"?")?;
        self.snapshots
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| ErrorKind::TimedOut)?
    }
}

/// Discovery never enters bridge mode. Only read advertisements or GATT metadata.
pub fn discover(device: Option<&str>) -> io::Result<String> {
    let mut cmd = native()?;
    if let Some(id) = device {
        if id.is_empty() || id.len() > 512 || id.chars().any(char::is_control) {
            return Err(ErrorKind::InvalidInput.into());
        }
        cmd.args(["--inspect", id]);
    } else {
        cmd.arg("--scan");
    }
    let mut helper = Helper(
        cmd.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?,
    );
    let stderr = helper.0.stderr.take().ok_or_else(lost)?;
    let diagnostic = thread::Builder::new()
        .name("ble-diagnostic".into())
        .spawn(move || {
            let mut bytes = Vec::new();
            stderr.take(2048).read_to_end(&mut bytes)?;
            Ok::<_, io::Error>(String::from_utf8_lossy(&bytes).trim().to_owned())
        })?;
    let output = helper.0.stdout.take().ok_or_else(lost)?;
    let (tx, rx) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("ble-discovery".into())
        .spawn(move || {
            let mut data = String::new();
            let result = output.take(262145).read_to_string(&mut data).map(|_| data);
            let _ = tx.send(result);
        })?;
    let data = rx
        .recv_timeout(Duration::from_secs(33))
        .map_err(|_| ErrorKind::TimedOut)??;
    if data.len() > 262144 {
        return Err(ErrorKind::InvalidData.into());
    }
    if !helper.0.wait()?.success() {
        let reason = diagnostic.join().map_err(|_| lost())??;
        if !reason.is_empty() {
            return Err(io::Error::other(reason));
        }
        return Err(lost());
    }
    Ok(format!("[{}]", data.lines().collect::<Vec<_>>().join(",")))
}

/// Open a new generation. Keep existing file profiles on the original bridge
/// unless an explicit native override was already configured.
pub fn open(profile: &str) -> io::Result<Box<dyn crate::Stream>> {
    open_with_scan(profile, false)
}

pub fn rescan(profile: &str) -> io::Result<crate::Connection> {
    open_with_scan(profile, true).map(crate::Connection::new)
}

fn diagnostic(pipe: impl Read) -> String {
    use std::io::BufRead;
    let mut bytes = Vec::new();
    let _ = io::BufReader::new(pipe.take(512)).read_until(b'\n', &mut bytes);
    String::from_utf8_lossy(&bytes)
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_owned()
}

fn open_with_scan(profile: &str, rescan: bool) -> io::Result<Box<dyn crate::Stream>> {
    let mut command = if let Some(data) = inline(profile) {
        let mut command = native()?;
        command.args(["--profile", &data]);
        command
    } else if !std::path::Path::new(profile).is_absolute() {
        return Err(ErrorKind::InvalidInput.into());
    } else if std::env::var_os("UPR_BLE_NATIVE").is_some() {
        let mut command = native()?;
        command.arg(profile);
        command
    } else {
        let python = std::env::var_os("UPR_BLE_PYTHON")
            .unwrap_or_else(|| if cfg!(windows) { "python" } else { "python3" }.into());
        let mut command = Command::new(python);
        command.args(["-I", "-u", "-c", BRIDGE, profile]);
        command
    };
    if rescan {
        command.env("UPR_BLE_RESCAN", "1");
    }
    spawn_bridge(command)
}

fn spawn_bridge(mut command: Command) -> io::Result<Box<dyn crate::Stream>> {
    command.stderr(Stdio::piped());
    let mut helper = Helper(
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?,
    );
    let mut stderr = helper.0.stderr.take().ok_or_else(lost)?;
    let (report, reason) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("ble-diagnostic".into())
        .spawn(move || {
            let text = diagnostic(&mut stderr);
            if !text.is_empty() {
                let _ = report.send(text);
            }
            let _ = io::copy(&mut stderr, &mut io::sink());
        })?;
    let stdin = helper.0.stdin.take().ok_or_else(lost)?;
    let stdout = helper.0.stdout.take().ok_or_else(lost)?;
    let (ready, status) = mpsc::sync_channel(1);
    let (rx, incoming) = mpsc::sync_channel(16);
    thread::Builder::new()
        .name("ble-rx".into())
        .spawn(move || receive(stdout, ready, rx))?;
    match status.recv_timeout(Duration::from_secs(35)) {
        Ok(true) => {}
        Err(mpsc::RecvTimeoutError::Timeout) => {
            return Err(io::Error::new(
                ErrorKind::TimedOut,
                "BLE startup timed out (35 s)",
            ));
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::NotConnected,
                format!(
                    "BLE startup: {}",
                    reason
                        .recv_timeout(Duration::from_millis(250))
                        .unwrap_or_else(|_| "helper stopped before GATT was ready".into())
                ),
            ));
        }
    }
    let (outgoing, tx) = mpsc::sync_channel(16);
    thread::Builder::new()
        .name("ble-tx".into())
        .spawn(move || transmit(stdin, tx))?;
    Ok(Box::new(Ble {
        helper,
        reason,
        incoming,
        outgoing,
        buffer: io::Cursor::default(),
    }))
}

impl Ble {
    fn failure(&self) -> io::Error {
        match self.reason.try_recv() {
            Ok(detail) => io::Error::new(ErrorKind::BrokenPipe, format!("BLE: {detail}")),
            Err(_) => lost(),
        }
    }
    fn check(&mut self) -> io::Result<()> {
        if self.helper.0.try_wait()?.is_some() {
            Err(self.failure())
        } else {
            Ok(())
        }
    }
}

impl Read for Ble {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        self.check()?;
        if self.buffer.position() == self.buffer.get_ref().len() as u64 {
            self.buffer = io::Cursor::new(self.incoming.try_recv().map_err(|e| match e {
                TryRecvError::Empty => io::Error::from(ErrorKind::WouldBlock),
                TryRecvError::Disconnected => self.failure(),
            })?);
        }
        self.buffer.read(buf)
    }
}

impl Write for Ble {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        self.check()?;
        let n = buf.len().min(BLOCK);
        self.outgoing
            .try_send(buf[..n].to_vec())
            .map_err(|e| match e {
                TrySendError::Full(_) => io::Error::from(ErrorKind::WouldBlock),
                TrySendError::Disconnected(_) => self.failure(),
            })?;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        // Acceptance into the transport does not signal a link-layer ACK.
        self.check()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_single_line_reason() {
        assert_eq!(
            diagnostic(&b"GATT connect: timeout\r\nmore"[..]),
            "GATT connect: timeout"
        );
        assert_eq!(diagnostic(&[b'x'; 1024][..]).len(), 512);
    }

    #[cfg(unix)]
    #[test]
    fn startup_reports_helper_failure() {
        let mut command = Command::new("sh");
        command.args(["-c", "echo 'GATT discovery: device offline' >&2; exit 1"]);
        let error = spawn_bridge(command).err().unwrap();
        assert_eq!(error.kind(), ErrorKind::NotConnected);
        assert!(error.to_string().contains("GATT discovery: device offline"));
    }

    #[cfg(unix)]
    #[test]
    fn idle_link_does_not_need_kiss_keepalives() {
        let mut command = Command::new("sh");
        command.args(["-c", "printf R; read -r line; printf 'K'"]);
        let mut stream = spawn_bridge(command).unwrap();
        assert_eq!(
            stream.read(&mut [0]).unwrap_err().kind(),
            ErrorKind::WouldBlock
        );
    }
}
