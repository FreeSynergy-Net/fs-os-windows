//! The owner of a named pipe: the user who made the pipe, as the system's own record of it.
//!
//! Pattern: Adapter (see the parent module). A client reads it to check that the server of a pipe is its own user (the process id alone
//! can be reused between the look and the use).

use std::os::windows::io::{AsRawHandle, BorrowedHandle};

use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{GetSecurityInfo, SE_KERNEL_OBJECT};
use windows_sys::Win32::Security::{GetLengthSid, IsValidSid, OWNER_SECURITY_INFORMATION};

use crate::{CallError, Sid};

/// The largest identifier the system writes (`SECURITY_MAX_SID_SIZE`).
const MAX_SID: usize = 68;

/// The owner of the pipe (or any kernel object) behind `pipe`. A pipe made by `create_pipe_server` is owned by the user of its process; a
/// server of the same user whose pipe has another owner (an elevated server without the owner part) is refused by a client that compares: it
/// fails closed.
///
/// # Errors
/// [`CallError`] when the system refuses (too little access) or answers an identifier that is not valid or longer than the system writes.
pub fn pipe_owner_sid(pipe: BorrowedHandle<'_>) -> Result<Sid, CallError> {
    let mut owner = std::ptr::null_mut();
    let mut descriptor = std::ptr::null_mut();
    // SAFETY: the borrowed handle is alive for the whole call; the owner and descriptor out pointers are valid; the other out values are not
    // wanted (null). The system allocates the descriptor that the owner points into; it is freed below.
    let code = unsafe {
        GetSecurityInfo(
            pipe.as_raw_handle().cast(),
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION,
            &raw mut owner,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &raw mut descriptor,
        )
    };
    if code != 0 {
        return Err(CallError {
            call: "GetSecurityInfo",
            code,
        });
    }
    let answer = copy_owner(owner);
    // SAFETY: the descriptor was allocated by the call above, `owner` is not used after this call and the descriptor is freed exactly once.
    unsafe { LocalFree(descriptor.cast()) };
    answer
}

fn copy_owner(owner: *mut core::ffi::c_void) -> Result<Sid, CallError> {
    let refuse = |call| CallError { call, code: 0 };
    if owner.is_null() {
        return Err(refuse("GetSecurityInfo owner"));
    }
    // SAFETY: the system just wrote this owner pointer into a descriptor it allocated; `IsValidSid` reads the header and checks the revision.
    if unsafe { IsValidSid(owner) } == 0 {
        return Err(refuse("IsValidSid"));
    }
    // SAFETY: the identifier is valid (checked above), so `GetLengthSid` reads its own length.
    let length = unsafe { GetLengthSid(owner) } as usize;
    if length == 0 || length > MAX_SID {
        return Err(refuse("GetLengthSid"));
    }
    // SAFETY: a valid identifier of `length` bytes lies wholly inside the descriptor that is still alive; the bytes are copied at once.
    let bytes = unsafe { std::slice::from_raw_parts(owner.cast::<u8>(), length) }.to_vec();
    Ok(Sid::from_bytes(bytes))
}
