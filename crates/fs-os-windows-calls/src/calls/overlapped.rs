//! One overlapped operation on a pipe handle: its event, its structure, and the wait with an end.
//!
//! Pattern: Adapter + Resource owner (see the parent module). The structure lives in a box, so it never moves while the system holds it.
//! Every exit of a started operation - completed, timed out, a failed wait, or the drop of `Op` - first cancels it and waits until the system
//! has let go, so no buffer and no structure is written after the call ended.

use std::time::Duration;

use windows_sys::Win32::Foundation::{
    ERROR_IO_PENDING, ERROR_OPERATION_ABORTED, GetLastError, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};

use super::handle::{Owned, last};
use crate::CallError;

/// The state of one operation.
pub(super) struct Op {
    event: Owned,
    overlapped: Box<OVERLAPPED>,
    pipe: HANDLE,
    pending: bool,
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
    /// A manual-reset event and a zeroed structure that names it, for operations on `pipe` (which must stay open while `Op` lives).
    pub(super) fn new(pipe: HANDLE) -> Result<Self, CallError> {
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
            pipe,
            pending: false,
        })
    }

    /// The pointer the start call passes; valid until `finish` returns or `self` is dropped.
    pub(super) fn pointer(&mut self) -> *mut OVERLAPPED {
        &raw mut *self.overlapped
    }

    /// Reads how a start call answered: `ok` is its return value (non-zero = success). An operation that is `Done` or `Pending` counts as
    /// started: from here on `finish` or the drop of `self` drains it.
    pub(super) fn started(&mut self, ok: i32) -> Started {
        if ok != 0 {
            self.pending = true;
            return Started::Done;
        }
        // SAFETY: `GetLastError` reads a thread-local value and has no argument.
        let code = unsafe { GetLastError() };
        if code == ERROR_IO_PENDING {
            self.pending = true;
            Started::Pending
        } else {
            Started::Failed(code)
        }
    }

    /// Cancels the started operation and waits until the system has let go of the structure and the buffer. Answers how that ended: the bytes
    /// when it completed anyway, `None` when it was aborted, an error for any other code.
    fn cancel_and_drain(&mut self, call: &'static str) -> Result<Option<u32>, CallError> {
        // SAFETY: the pipe handle is alive (the caller keeps it open while `Op` lives) and the structure is the one the operation was started
        // with; a failure of the cancel (nothing left to cancel) is fine, the wait below decides.
        unsafe { CancelIoEx(self.pipe, self.pointer()) };
        let mut bytes: u32 = 0;
        // SAFETY: as above, `bytes` is a valid out pointer; the last argument 1 makes the call wait for the system to finish with the structure.
        let ok = unsafe { GetOverlappedResult(self.pipe, self.pointer(), &raw mut bytes, 1) };
        self.pending = false;
        if ok != 0 {
            return Ok(Some(bytes));
        }
        let error = last(call);
        if error.code == ERROR_OPERATION_ABORTED {
            Ok(None)
        } else {
            Err(error)
        }
    }

    /// Waits for the started operation for `limit` (`None` = without end). `Ok(Some(bytes))` = finished; `Ok(None)` = the limit passed, the
    /// operation was cancelled and drained (only `ERROR_OPERATION_ABORTED` means that; any other code is an error). A failed wait cancels and
    /// drains too before it answers.
    pub(super) fn finish(
        &mut self,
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
        if waited == WAIT_OBJECT_0 {
            let mut bytes: u32 = 0;
            // SAFETY: the pipe handle is alive, the structure is ours, `bytes` is a valid out pointer; the event is signalled, so the call
            // does not wait (the last argument is 0).
            let ok = unsafe { GetOverlappedResult(self.pipe, self.pointer(), &raw mut bytes, 0) };
            self.pending = false;
            return if ok != 0 {
                Ok(Some(bytes))
            } else {
                Err(last(call))
            };
        }
        let wait_failed = (waited != WAIT_TIMEOUT).then(|| last("WaitForSingleObject"));
        let drained = self.cancel_and_drain(call);
        match wait_failed {
            Some(error) => Err(error),
            None => drained,
        }
    }
}

impl Drop for Op {
    fn drop(&mut self) {
        if self.pending {
            // The result is not wanted: the point is that the system lets go of the structure and the buffer before they are freed.
            let _ = self.cancel_and_drain("drop");
        }
    }
}

#[cfg(test)]
mod rows {
    use std::os::windows::io::AsRawHandle;
    use std::time::Duration;

    use windows_sys::Win32::System::Pipes::ConnectNamedPipe;

    use super::{Op, Started};
    use crate::calls::{accept_pipe_client, create_pipe_server};

    #[test]
    fn a_started_operation_that_is_dropped_is_cancelled_and_the_pipe_stays_usable() {
        let name = format!("fs-os-windows-calls-drop-{}", std::process::id());
        let server = create_pipe_server(&name, true).unwrap();
        let raw = server.as_raw_handle().cast();
        {
            let mut operation = Op::new(raw).unwrap();
            // SAFETY: the handle is alive for the whole block; the structure is boxed in `operation`, which is dropped (and so drained) here.
            let ok = unsafe { ConnectNamedPipe(raw, operation.pointer()) };
            assert!(matches!(operation.started(ok), Started::Pending));
        }
        // The cancelled wait left no client connected and the instance can wait again, which times out.
        assert!(
            !accept_pipe_client(
                std::os::windows::io::AsHandle::as_handle(&server),
                Duration::from_millis(100)
            )
            .unwrap()
        );
    }
}
