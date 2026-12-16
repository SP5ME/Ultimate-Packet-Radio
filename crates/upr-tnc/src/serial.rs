// SPDX-License-Identifier: GPL-3.0-only
//! Serial and USB UART byte streams. KISS parsing and retry queues live upstream.
//! 8N1 with no flow control. Idle reads report WouldBlock. Device loss may be
//! signalled by EOF or a driver error. Windows writes have a 1 ms driver timeout.

use std::{
    fs::File,
    io::{self, ErrorKind, Read, Write},
};

pub fn open(path: &str, baud: u32) -> io::Result<Box<dyn crate::Stream>> {
    // One rate table for both platforms. Validate before touching the device.
    const RATES: &[u32] = &[1200, 2400, 4800, 9600, 19200, 38400, 57600, 115200];
    let index = RATES
        .iter()
        .position(|&rate| rate == baud)
        .ok_or_else(|| io::Error::from(ErrorKind::InvalidInput))?;
    #[cfg(unix)]
    let file = {
        use libc::*;
        let rates = [B1200, B2400, B4800, B9600, B19200, B38400, B57600, B115200];
        configure(path, rates[index])?
    };
    #[cfg(windows)]
    let file = configure(path, RATES[index])?;
    Ok(Box::new(Serial(file)))
}

struct Serial(File);

impl Read for Serial {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self.0.read(buf) {
            // With MAXDWORD interval and zero totals, idle COM reads return zero.
            #[cfg(windows)]
            Ok(0) if !buf.is_empty() => Err(ErrorKind::WouldBlock.into()),
            #[cfg(unix)]
            Err(e) if e.raw_os_error() == Some(libc::EIO) => Ok(0),
            result => result,
        }
    }
}

impl Write for Serial {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self.0.write(buf) {
            Ok(0) if !buf.is_empty() => Err(ErrorKind::WouldBlock.into()),
            result => result,
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        // No userspace buffer. Do not wait for the UART to physically drain.
        Ok(())
    }
}

#[cfg(unix)]
fn configure(path: &str, speed: libc::speed_t) -> io::Result<File> {
    use std::{
        os::{
            fd::AsRawFd,
            unix::fs::{FileTypeExt, OpenOptionsExt},
        },
        path::Path,
    };
    let real = Path::new(path).canonicalize()?;
    if !real.starts_with("/dev") || !real.metadata()?.file_type().is_char_device() {
        return Err(ErrorKind::InvalidInput.into());
    }
    let file = File::options()
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW | libc::O_NOCTTY)
        .read(true)
        .write(true)
        .open(real)?;
    let fd = file.as_raw_fd();
    let check = |rc: i32| {
        if rc == -1 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    };
    // SAFETY: fd is borrowed from a live File. tcgetattr fills the local
    // structure before inspection. TIOCEXCL takes no pointer argument.
    unsafe {
        let mut settings: libc::termios = std::mem::zeroed();
        check(libc::tcgetattr(fd, &mut settings))?;
        libc::cfmakeraw(&mut settings);
        settings.c_iflag &= !(libc::IXON | libc::IXOFF | libc::IXANY);
        settings.c_cflag &= !(libc::CRTSCTS | libc::CSTOPB | libc::PARENB | libc::CSIZE);
        settings.c_cflag |= libc::CLOCAL | libc::CREAD | libc::CS8;
        // A nonblocking read with VMIN=0 can look like EOF while idle.
        settings.c_cc[libc::VMIN] = 1;
        settings.c_cc[libc::VTIME] = 0;
        check(libc::cfsetispeed(&mut settings, speed))?;
        check(libc::cfsetospeed(&mut settings, speed))?;
        check(libc::tcsetattr(fd, libc::TCSANOW, &settings))?;
        check(libc::ioctl(fd, libc::TIOCEXCL as _))?;
    }
    Ok(file)
}

#[cfg(windows)]
fn configure(path: &str, baud: u32) -> io::Result<File> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::Devices::Communication::{
        COMMTIMEOUTS, DCB, GetCommState, NOPARITY, ONESTOPBIT, SetCommState, SetCommTimeouts,
    };
    let name = path
        .strip_prefix(r"\\.\")
        .unwrap_or(path)
        .to_ascii_uppercase();
    let number = name
        .strip_prefix("COM")
        .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|&n| n != 0)
        .ok_or_else(|| io::Error::from(ErrorKind::InvalidInput))?;
    let file = File::options()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(format!(r"\\.\COM{number}"))?;
    let handle = file.as_raw_handle();
    let mut state = DCB {
        DCBlength: std::mem::size_of::<DCB>() as u32,
        ..Default::default()
    };
    let timeouts = COMMTIMEOUTS {
        ReadIntervalTimeout: u32::MAX,
        WriteTotalTimeoutConstant: 1,
        ..Default::default()
    };
    // SAFETY: all structures are valid and live across these synchronous
    // Win32 calls. The File owns and closes the handle on every exit path.
    unsafe {
        if GetCommState(handle, &mut state) == 0 {
            return Err(io::Error::last_os_error());
        }
        state._bitfield = 1; // fBinary only
        state.ByteSize = 8;
        state.BaudRate = baud;
        state.StopBits = ONESTOPBIT;
        state.Parity = NOPARITY;
        if SetCommState(handle, &state) == 0 || SetCommTimeouts(handle, &timeouts) == 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_settings() {
        assert_eq!(
            open("bad", 0).err().unwrap().kind(),
            ErrorKind::InvalidInput
        );
        #[cfg(unix)]
        assert!(open("/dev/null", 9600).is_err());
        #[cfg(windows)]
        assert!(open("COM1/other", 9600).is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn pty_is_binary_idle_nonblocking_and_reports_hangup() -> io::Result<()> {
        use std::os::fd::FromRawFd;
        use std::ptr::null;
        let (mut master, mut slave) = (-1, -1);
        // SAFETY: openpty receives two writable descriptors, optional arguments
        // are null. On success each new descriptor is adopted once by File.
        let (mut peer, original) = unsafe {
            if libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                null(),
                null(),
            ) != 0
            {
                return Err(io::Error::last_os_error());
            }
            (File::from_raw_fd(master), File::from_raw_fd(slave))
        };
        let mut serial = open(&format!("/proc/self/fd/{slave}"), 115200)?;
        drop(original);
        let mut buf = [0; 8];
        assert_eq!(
            serial.read(&mut buf).unwrap_err().kind(),
            ErrorKind::WouldBlock
        );
        let bytes = [0, 10, 13, 17, 19, 192, 219, 255];
        peer.write_all(&bytes)?;
        serial.read_exact(&mut buf)?;
        assert_eq!(buf, bytes);
        buf.fill(0);
        serial.write_all(&bytes)?;
        peer.read_exact(&mut buf)?;
        assert_eq!(buf, bytes);
        drop(peer);
        assert_eq!(serial.read(&mut buf)?, 0);
        Ok(())
    }
}
