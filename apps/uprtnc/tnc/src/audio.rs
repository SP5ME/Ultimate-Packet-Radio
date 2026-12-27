// SPDX-License-Identifier: GPL-3.0-only
use crate::modem::RATE;
use std::{io, mem::size_of, ptr};
use windows_sys::Win32::Media::Audio::*;

const HEADER_SIZE: u32 = size_of::<WAVEHDR>() as u32;

fn format() -> WAVEFORMATEX {
    WAVEFORMATEX {
        wFormatTag: 1,
        nChannels: 1,
        nSamplesPerSec: RATE as u32,
        nAvgBytesPerSec: (RATE * 2) as u32,
        nBlockAlign: 2,
        wBitsPerSample: 16,
        cbSize: 0,
    }
}

fn check(result: u32, operation: &str) -> io::Result<()> {
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::other(format!("{operation}: WinMM {result}")))
    }
}

struct Buffer {
    samples: Box<[i16]>,
    header: Box<WAVEHDR>,
}

impl Buffer {
    fn new(samples: Box<[i16]>) -> Self {
        let mut buffer = Self {
            samples,
            header: Box::default(),
        };
        buffer.header.lpData = buffer.samples.as_mut_ptr().cast();
        buffer.header.dwBufferLength = (buffer.samples.len() * 2) as u32;
        buffer
    }

    fn flags(&self) -> u32 {
        // SAFETY: WinMM asynchronously updates these fields in the pinned allocation.
        unsafe { ptr::read_volatile(&raw const self.header.dwFlags) }
    }
}

pub struct Capture {
    handle: HWAVEIN,
    buffers: Vec<Buffer>,
    next: usize,
}

impl Capture {
    pub fn open(device: u32) -> io::Result<Self> {
        let mut capture = Self {
            handle: ptr::null_mut(),
            buffers: Vec::new(),
            next: 0,
        };
        // SAFETY: format is valid PCM. Each buffer is owned until reset and unprepare.
        unsafe {
            check(
                waveInOpen(&mut capture.handle, device, &format(), 0, 0, 0),
                "open input",
            )?;
            for _ in 0..6 {
                let mut buffer = Buffer::new(vec![0; RATE / 100].into_boxed_slice());
                check(
                    waveInPrepareHeader(capture.handle, &mut *buffer.header, HEADER_SIZE),
                    "prepare input",
                )?;
                capture.buffers.push(buffer);
                let buffer = capture.buffers.last_mut().unwrap();
                check(
                    waveInAddBuffer(capture.handle, &mut *buffer.header, HEADER_SIZE),
                    "queue input",
                )?;
            }
            check(waveInStart(capture.handle), "start input")?;
        }
        Ok(capture)
    }

    pub fn drain(&mut self, mut receive: impl FnMut(&[i16])) -> io::Result<()> {
        for _ in 0..self.buffers.len() {
            let buffer = &mut self.buffers[self.next];
            if buffer.flags() & WHDR_DONE == 0 {
                break;
            }
            // SAFETY: WHDR_DONE transfers the filled audio buffer back to us.
            let bytes = unsafe { ptr::read_volatile(&raw const buffer.header.dwBytesRecorded) };
            receive(&buffer.samples[..(bytes as usize / 2).min(buffer.samples.len())]);
            unsafe {
                check(
                    waveInAddBuffer(self.handle, &mut *buffer.header, HEADER_SIZE),
                    "requeue input",
                )?;
            }
            self.next = (self.next + 1) % self.buffers.len();
        }
        Ok(())
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        if self.handle.is_null() {
            return;
        }
        // SAFETY: reset synchronously returns outstanding buffers before releasing them.
        unsafe {
            waveInReset(self.handle);
            for mut buffer in self.buffers.drain(..) {
                if waveInUnprepareHeader(self.handle, &mut *buffer.header, HEADER_SIZE) != 0 {
                    // A driver retaining the buffer must not receive freed memory.
                    std::mem::forget(buffer);
                }
            }
            waveInClose(self.handle);
        }
    }
}

pub struct Output {
    handle: HWAVEOUT,
    buffer: Option<Buffer>,
}

impl Output {
    pub fn open(device: u32) -> io::Result<Self> {
        let mut handle = ptr::null_mut();
        // SAFETY: format is valid PCM and the output handle is returned synchronously.
        unsafe {
            check(
                waveOutOpen(&mut handle, device, &format(), 0, 0, 0),
                "open output",
            )?;
        }
        Ok(Self {
            handle,
            buffer: None,
        })
    }

    pub fn play(&mut self, samples: Vec<i16>) -> io::Result<()> {
        assert!(self.buffer.is_none());
        let mut buffer = Buffer::new(samples.into_boxed_slice());
        // SAFETY: buffer is retained after prepare, including on a write failure.
        unsafe {
            check(
                waveOutPrepareHeader(self.handle, &mut *buffer.header, HEADER_SIZE),
                "prepare output",
            )?;
            self.buffer = Some(buffer);
            let buffer = self.buffer.as_mut().unwrap();
            check(
                waveOutWrite(self.handle, &mut *buffer.header, HEADER_SIZE),
                "write output",
            )
        }
    }

    pub fn completed(&mut self) -> io::Result<bool> {
        if self
            .buffer
            .as_ref()
            .is_some_and(|buffer| buffer.flags() & WHDR_DONE != 0)
        {
            self.release()?;
            return Ok(true);
        }
        Ok(false)
    }

    fn release(&mut self) -> io::Result<()> {
        if let Some(buffer) = self.buffer.as_mut() {
            // SAFETY: on success WinMM no longer references this allocation.
            unsafe {
                check(
                    waveOutUnprepareHeader(self.handle, &mut *buffer.header, HEADER_SIZE),
                    "release output",
                )?;
            }
            self.buffer = None;
        }
        Ok(())
    }

    pub fn cancel(&mut self) -> io::Result<()> {
        // SAFETY: the handle owns the queued audio buffer.
        unsafe {
            check(waveOutReset(self.handle), "reset output")?;
        }
        self.release()
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        if self.buffer.is_some() && self.cancel().is_err() {
            std::mem::forget(self.buffer.take());
        }
        // SAFETY: the handle remains valid until close.
        unsafe {
            waveOutClose(self.handle);
        }
    }
}
