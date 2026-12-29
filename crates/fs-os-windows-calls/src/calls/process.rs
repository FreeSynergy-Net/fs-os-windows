//! A handle of a process and when that process was created.
//!
//! Pattern: Adapter (see the parent module): safe signatures, every `unsafe` block with its `SAFETY` comment.

use std::os::windows::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle};

use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

use super::handle::last;
use crate::CallError;

/// A handle of the process `pid` that may be asked about its times (never more), owned by the caller.
///
/// # Errors
/// [`CallError`] when the process is gone or cannot be looked at.
pub fn open_process_handle(pid: u32) -> Result<OwnedHandle, CallError> {
    // SAFETY: plain call with value arguments; a null return means failure and is checked below.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return Err(last("OpenProcess"));
    }
    // SAFETY: the handle was just returned by a successful call, is not null and is owned by nobody else; the owned handle closes it.
    Ok(unsafe { OwnedHandle::from_raw_handle(process.cast()) })
}

/// When the process behind `process` was created, as the system's file time (100 ns since 1601). Two looks at the same process give the
/// same value, a reused process id gives another: use it for equality only, never as a clock.
///
/// # Errors
/// [`CallError`] when the system refuses (a handle that is no process handle, or too little access).
pub fn process_creation_time(process: BorrowedHandle<'_>) -> Result<u64, CallError> {
    let zero = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
    // SAFETY: the borrowed handle is alive for the call; the four out values are valid pointers to `FILETIME`.
    let ok = unsafe {
        GetProcessTimes(
            process.as_raw_handle().cast(),
            &raw mut created,
            &raw mut exited,
            &raw mut kernel,
            &raw mut user,
        )
    };
    if ok == 0 {
        return Err(last("GetProcessTimes"));
    }
    Ok((u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime))
}
