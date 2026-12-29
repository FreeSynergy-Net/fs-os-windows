//! One end of a connected pipe as the contract's stream.
//!
//! Pattern: Adapter - `Read` and `Write` over the calls of `fs-os-windows-calls`; `end` hands out the handle itself, which is what the
//! peer part reads (the facts of the other end never come from what the stream says about itself). Dropping closes the handle.

use std::io::{self, Read, Write};
use std::os::windows::io::{AsHandle, OwnedHandle};
use std::time::Duration;

use fs_core_os::sealed::Sealed;
use fs_core_os::{Duplex, OsBorrowed};
use fs_os_windows_calls::{pipe_flush, pipe_read, pipe_write};

/// A connected end of a named pipe (a server instance that took a client, or a client end).
///
/// The bounds of a read and of a write are kept here and passed to every call; a zero bound is refused. A write that passed its bound
/// leaves the position of the stream unknown, so the stream is broken from then on and refuses every further call.
pub(crate) struct PipeStream {
    handle: OwnedHandle,
    read_bound: Option<Duration>,
    write_bound: Option<Duration>,
    broken: bool,
}

impl PipeStream {
    pub(crate) fn new(handle: OwnedHandle) -> Self {
        Self {
            handle,
            read_bound: None,
            write_bound: None,
            broken: false,
        }
    }

    fn check_alive(&self) -> io::Result<()> {
        if self.broken {
            Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "the stream passed a bound while writing and is dropped",
            ))
        } else {
            Ok(())
        }
    }
}

fn checked_bound(bound: Option<Duration>) -> io::Result<Option<Duration>> {
    match bound {
        Some(zero) if zero.is_zero() => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a bound of zero is refused",
        )),
        other => Ok(other),
    }
}

impl Sealed for PipeStream {}

impl Read for PipeStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.check_alive()?;
        let read = pipe_read(self.handle.as_handle(), buffer, self.read_bound)
            .map_err(io::Error::other)?;
        read.ok_or_else(|| io::Error::from(io::ErrorKind::TimedOut))
    }
}

impl Write for PipeStream {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.check_alive()?;
        let written = pipe_write(self.handle.as_handle(), data, self.write_bound)
            .map_err(io::Error::other)?;
        if let Some(count) = written {
            return Ok(count);
        }
        // the bound passed: how much went is not known, the stream is broken from now on
        self.broken = true;
        Err(io::Error::from(io::ErrorKind::TimedOut))
    }

    fn flush(&mut self) -> io::Result<()> {
        self.check_alive()?;
        pipe_flush(self.handle.as_handle()).map_err(io::Error::other)
    }
}

impl Duplex for PipeStream {
    fn end(&self) -> OsBorrowed<'_> {
        self.handle.as_handle()
    }

    fn set_read_bound(&mut self, bound: Option<Duration>) -> io::Result<()> {
        self.read_bound = checked_bound(bound)?;
        Ok(())
    }

    fn set_write_bound(&mut self, bound: Option<Duration>) -> io::Result<()> {
        self.write_bound = checked_bound(bound)?;
        Ok(())
    }
}
