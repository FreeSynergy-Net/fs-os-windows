//! One overlapped operation on a pipe handle: its event, its structure, and the wait with an end.
//!
//! Pattern: Adapter + Resource owner (see the parent module). The structure lives in a box, so it never moves while the system holds it,
//! and every operation is finished or cancelled-and-drained before `finish` returns, so no buffer is ever written after the call ended.

use std::time::Duration;

use windows_sys::Win32::Foundation::{
    ERROR_IO_PENDING, GetLastError, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};

use super::handle::{Owned, last};
use crate::CallError;

/// The state of one started operation.
pub(super) struct Op {
    event: Owned,
    overlapped: Box<OVERLAPPED>,
}

/// How the start call answered.
pub(super) enum Started {
    /// The call answered at once with success.
    Done,
    /// The call answered with `ERROR_IO_PENDING`: the operation runs.
    Pending,
    /// The call failed with this code.
    Failed(u32),
}

impl Op {
    /// A manual-reset event and a zeroed structure that names it.
    pub(super) fn new() -> Result<Self, CallError> {
        // SAFETY: plain call with value arguments and null pointers (no attributes, no name); a null return means failure, checked below.
        let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
        if event.is_null() {
            return Err(last("CreateEventW"));
        }
        // SAFETY: an all-zero `OVERLAPPED` is the documented starting state (no offset, no internal use yet).
        let mut overlapped: Box<OVERLAPPED> = Box::new(unsafe { std::mem::zeroed() });
        overlapped.hEvent = event;
        Ok(Self {
            event: Owned(event),
            overlapped,
        })
    }

    /// The pointer the start call passes; valid until `finish` returns.
    pub(super) fn pointer(&mut self) -> *mut OVERLAPPED {
        &raw mut *self.overlapped
    }

    /// Reads how a start call answered: `ok` is its return value (non-zero = success).
    pub(super) fn started(ok: i32) -> Started {
        if ok != 0 {
            return Started::Done;
        }
        // SAFETY: `GetLastError` reads a thread-local value and has no argument.
        let code = unsafe { GetLastError() };
        if code == ERROR_IO_PENDING {
            Started::Pending
        } else {
            Started::Failed(code)
        }
    }

    /// Waits for the started operation on `pipe` for `limit` (`None` = without end). `Ok(Some(bytes))` = finished; `Ok(None)` = the limit
    /// passed, the operation was cancelled and drained.
    pub(super) fn finish(
        &mut self,
        pipe: HANDLE,
        call: &'static str,
        limit: Option<Duration>,
    ) -> Result<Option<u32>, CallError> {
        let millis = limit.map_or(INFINITE, |wait| {
            u32::try_from(wait.as_millis())
                .unwrap_or(INFINITE - 1)
                .min(INFINITE - 1)
        });
        // SAFETY: the event handle is owned by `self` and open.
        let waited = unsafe { WaitForSingleObject(self.event.0, millis) };
        let timed_out = waited == WAIT_TIMEOUT;
        if waited != WAIT_OBJECT_0 && !timed_out {
            return Err(last("WaitForSingleObject"));
        }
        if timed_out {
            // SAFETY: the handle is alive and the structure is the one the operation was started with; a failure (nothing to cancel) is fine.
            unsafe { CancelIoEx(pipe, self.pointer()) };
        }
        let mut bytes: u32 = 0;
        // SAFETY: the handle is alive, the structure is ours, `bytes` is a valid out pointer; after a cancel the call waits for the system to
        // let go of the structure and the buffer (the last argument is 1).
        let ok = unsafe {
            GetOverlappedResult(pipe, self.pointer(), &raw mut bytes, i32::from(timed_out))
        };
        if ok != 0 {
            return Ok(Some(bytes));
        }
        if timed_out {
            return Ok(None);
        }
        Err(last(call))
    }
}
