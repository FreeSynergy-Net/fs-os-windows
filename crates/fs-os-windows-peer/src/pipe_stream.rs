//! One end of a connected pipe as the contract's stream.
//!
//! Pattern: Adapter - `Read` and `Write` over the calls of `fs-os-windows-calls`; `end` hands out the handle itself, which is what the
//! peer part reads (the facts of the other end never come from what the stream says about itself). Dropping closes the handle.

use std::io::{self, Read, Write};
use std::os::windows::io::{AsHandle, OwnedHandle};

use fs_core_os::sealed::Sealed;
use fs_core_os::{Duplex, OsBorrowed};
use fs_os_windows_calls::{pipe_flush, pipe_read, pipe_write};

/// A connected end of a named pipe (a server instance that took a client, or a client end).
pub(crate) struct PipeStream {
    handle: OwnedHandle,
}

impl PipeStream {
    pub(crate) fn new(handle: OwnedHandle) -> Self {
        Self { handle }
    }
}

impl Sealed for PipeStream {}

impl Read for PipeStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        pipe_read(self.handle.as_handle(), buffer).map_err(io::Error::other)
    }
}

impl Write for PipeStream {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        pipe_write(self.handle.as_handle(), data).map_err(io::Error::other)
    }

    fn flush(&mut self) -> io::Result<()> {
        pipe_flush(self.handle.as_handle()).map_err(io::Error::other)
    }
}

impl Duplex for PipeStream {
    fn end(&self) -> OsBorrowed<'_> {
        self.handle.as_handle()
    }
}
