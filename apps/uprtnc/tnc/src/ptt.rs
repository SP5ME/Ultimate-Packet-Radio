// SPDX-License-Identifier: GPL-3.0-only
use std::{
    fs::File,
    io,
    mem::size_of,
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
};
use windows_sys::Win32::Devices::Communication::{
    CLRDTR, CLRRTS, DCB, EscapeCommFunction, GetCommState, SETDTR, SETRTS, SetCommState,
};

pub struct Ptt {
    file: File,
    on: u32,
    off: u32,
}

impl Ptt {
    pub fn open(port: u16, line: &str) -> io::Result<Self> {
        let (on, off) = match line {
            "RTS" => (SETRTS, CLRRTS),
            "DTR" => (SETDTR, CLRDTR),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "invalid PTT line",
                ));
            }
        };
        let file = File::options()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(format!(r"\\.\COM{port}"))?;
        let ptt = Self { file, on, off };
        let mut state = DCB {
            DCBlength: size_of::<DCB>() as u32,
            ..Default::default()
        };
        // SAFETY: the File owns a serial handle and DCB is valid for both calls.
        unsafe {
            if GetCommState(ptt.file.as_raw_handle(), &mut state) == 0 {
                return Err(io::Error::last_os_error());
            }
            // Disable automatic RTS/DTR control before explicit line switching.
            state._bitfield &= !((3 << 4) | (3 << 12));
            if SetCommState(ptt.file.as_raw_handle(), &state) == 0 {
                return Err(io::Error::last_os_error());
            }
        }
        ptt.set(false)?;
        Ok(ptt)
    }

    pub fn set(&self, active: bool) -> io::Result<()> {
        // SAFETY: the serial handle remains owned by this object.
        if unsafe {
            EscapeCommFunction(
                self.file.as_raw_handle(),
                if active { self.on } else { self.off },
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl Drop for Ptt {
    fn drop(&mut self) {
        let _ = self.set(false);
    }
}
