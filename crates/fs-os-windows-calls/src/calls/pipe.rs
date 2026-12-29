//! The client of a named pipe: its process id.
//!
//! Pattern: Adapter (see the parent module).

use std::os::windows::io::{AsRawHandle, BorrowedHandle};

use windows_sys::Win32::System::Pipes::GetNamedPipeClientProcessId;

use super::handle::last;
use crate::CallError;

/// The process id of the client of the named pipe whose SERVER end is `pipe`.
///
/// # Errors
/// [`CallError`] when the handle is not a server end of a pipe or the system refuses.
pub fn pipe_client_pid(pipe: BorrowedHandle<'_>) -> Result<u32, CallError> {
    let mut pid: u32 = 0;
    // SAFETY: the borrowed handle is alive for the whole call; `pid` is a valid out pointer to a `u32`.
    let ok = unsafe { GetNamedPipeClientProcessId(pipe.as_raw_handle().cast(), &raw mut pid) };
    if ok == 0 {
        return Err(last("GetNamedPipeClientProcessId"));
    }
    Ok(pid)
}
