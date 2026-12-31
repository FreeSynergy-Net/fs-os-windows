//! The handle owner and the last error.
//!
//! Pattern: Adapter (see the parent module): `Owned` closes a handle once, in `Drop`.

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE};

use crate::CallError;

/// The code of the last failed call of this thread.
pub(crate) fn last(call: &'static str) -> CallError {
    // SAFETY: `GetLastError` reads a thread-local value and has no argument.
    let code = unsafe { GetLastError() };
    CallError { call, code }
}

/// A handle that this module closes in `Drop`, once.
pub(crate) struct Owned(pub(crate) HANDLE);

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: the handle was returned by a successful call, is not null, is owned by this value alone and is closed only here.
        unsafe { CloseHandle(self.0) };
    }
}
