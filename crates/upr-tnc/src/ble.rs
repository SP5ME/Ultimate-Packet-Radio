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

/// Open a new generation. Discovery and subscription are bounded by 35 s.
/// After startup, callers must handle short writes and WouldBlock.
pub fn open(profile: &str) -> io::Result<Box<dyn crate::Stream>> {
    // Only the operator's process environment may select an executable.
    // A profile obtained from the radio configuration is data, never a command.
    let mut command = if let Some(native) = std::env::var_os("UPR_BLE_NATIVE") {
        if !std::path::Path::new(&native).is_absolute()
            || !std::path::Path::new(profile).is_absolute()
        {
            return Err(ErrorKind::InvalidInput.into());
        }
        let mut command = Command::new(native);
        command.arg(profile);
        command
    } else {
        let python = std::env::var_os("UPR_BLE_PYTHON")
            .unwrap_or_else(|| if cfg!(windows) { "python" } else { "python3" }.into());
        let mut command = Command::new(python);
        command.args(["-I", "-u", "-c", BRIDGE, profile]);
        command
    };
    let mut helper = Helper(
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?,
    );
    let stdin = helper.0.stdin.take().ok_or_else(lost)?;
    let stdout = helper.0.stdout.take().ok_or_else(lost)?;
    let (ready, status) = mpsc::sync_channel(1);
    let (rx, incoming) = mpsc::sync_channel(16);
    thread::Builder::new()
        .name("ble-rx".into())
        .spawn(move || receive(stdout, ready, rx))?;
    match status.recv_timeout(Duration::from_secs(35)) {
        Ok(true) => {}
        Err(mpsc::RecvTimeoutError::Timeout) => return Err(ErrorKind::TimedOut.into()),
        _ => {
            return Err(io::Error::new(
                ErrorKind::NotConnected,
                "BLE startup failed: check helper, profile and permissions",
            ));
        }
    }
    let (outgoing, tx) = mpsc::sync_channel(16);
    thread::Builder::new()
        .name("ble-tx".into())
        .spawn(move || transmit(stdin, tx))?;
    Ok(Box::new(Ble {
        helper,
        incoming,
        outgoing,
        buffer: io::Cursor::default(),
    }))
}

impl Ble {
    fn check(&mut self) -> io::Result<()> {
        if self.helper.0.try_wait()?.is_some() {
            Err(lost())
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
                TryRecvError::Disconnected => lost(),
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
                TrySendError::Disconnected(_) => lost(),
            })?;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        // Acceptance into the transport does not signal a link-layer ACK.
        self.check()
    }
}
