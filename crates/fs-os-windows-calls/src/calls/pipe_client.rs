//! The client end of a named pipe.
//!
//! Pattern: Adapter (see the parent module). The server may learn who the client is, but never act as the client (the identification level of
//! impersonation).

use std::os::windows::io::{FromRawHandle, OwnedHandle};

use windows_sys::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_OVERLAPPED, OPEN_EXISTING, SECURITY_IDENTIFICATION,
    SECURITY_SQOS_PRESENT,
};

use super::handle::last;
use super::pipe_name::pipe_path;
use crate::CallError;

/// Opens the pipe `leaf` (`\\.\pipe\<leaf>`) for reading and writing, with no sharing, the identification level and overlapped (like the server end, so `pipe_read` and `pipe_write` serve both).
///
/// # Errors
/// [`CallError`] for a leaf that is not plain, or a refusal of the system (no such pipe, all instances busy, the access list says no).
pub fn connect_pipe(leaf: &str) -> Result<OwnedHandle, CallError> {
    let name = pipe_path(leaf)?;
    // SAFETY: `name` is a NUL-terminated wide string alive through the call; the security attributes and the template handle are null (allowed);
    // the other arguments are values. The returned handle is checked below.
    let pipe = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            std::ptr::null(),
            OPEN_EXISTING,
            SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION | FILE_FLAG_OVERLAPPED,
            std::ptr::null_mut(),
        )
    };
    if pipe == INVALID_HANDLE_VALUE {
        return Err(last("CreateFileW"));
    }
    // SAFETY: the handle was just returned by a successful call, is not invalid and is owned by nobody else; the owned handle closes it.
    Ok(unsafe { OwnedHandle::from_raw_handle(pipe.cast()) })
}
