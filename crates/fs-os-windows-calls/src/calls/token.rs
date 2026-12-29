//! The users: the token of a process or of a pipe client and the identifier copied out of it.
//!
//! Pattern: Adapter (see the parent module): safe signatures, every `unsafe` block with its `SAFETY` comment.

use std::os::windows::io::{AsRawHandle, BorrowedHandle};

use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, GetLastError, HANDLE};
use windows_sys::Win32::Security::{
    GetTokenInformation, RevertToSelf, SecurityAnonymous, TOKEN_QUERY, TOKEN_USER,
    TokenImpersonationLevel, TokenUser,
};
use windows_sys::Win32::System::Pipes::ImpersonateNamedPipeClient;
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentThread, OpenProcess, OpenProcessToken, OpenThreadToken,
    PROCESS_QUERY_LIMITED_INFORMATION,
};

use super::handle::{Owned, last};
use super::ident::copy_sid;
use crate::{CallError, Sid};

/// The user of the token of the process `pid`. NEVER the identity of a peer: a process id can name another process by the time it is
/// looked at (a pipe client ends, the id is reused); a peer is judged by [`pipe_client_user_sid`].
///
/// # Errors
/// [`CallError`] when the process is gone or cannot be looked at (the caller must treat that as "unknown", never as "same user").
pub fn process_user_sid(pid: u32) -> Result<Sid, CallError> {
    // SAFETY: plain call with value arguments; a null return means failure and is checked below.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return Err(last("OpenProcess"));
    }
    let process = Owned(process);
    user_of_process_handle(process.0)
}

/// Puts the thread back to its own identity when dropped; a revert that fails ends the process (a thread must never go on as the client).
struct Revert;

impl Drop for Revert {
    fn drop(&mut self) {
        // SAFETY: no argument; reverts the impersonation of the calling thread, the thread that made this guard.
        if unsafe { RevertToSelf() } == 0 {
            std::process::abort();
        }
    }
}

/// The user of the client of the named pipe whose SERVER end is `pipe`, read from the token the pipe gives (never from a process id, which
/// can be reused after the client ends). An anonymous token is refused: its user is unknown.
///
/// # Errors
/// [`CallError`] when the client gave no token, only an anonymous one, or the system refuses.
pub fn pipe_client_user_sid(pipe: BorrowedHandle<'_>) -> Result<Sid, CallError> {
    // SAFETY: the borrowed handle is alive for the call; on success this thread impersonates the client until `RevertToSelf`.
    if unsafe { ImpersonateNamedPipeClient(pipe.as_raw_handle().cast()) } == 0 {
        return Err(last("ImpersonateNamedPipeClient"));
    }
    let reverting = Revert;
    let mut token: HANDLE = std::ptr::null_mut();
    // SAFETY: the pseudo handle of the thread is valid; `OpenAsSelf` = 1 opens the token with the access of the process, as the
    // impersonating thread may not be allowed to open it; `token` is a valid out pointer.
    let ok = unsafe { OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, 1, &raw mut token) };
    let opened = if ok == 0 || token.is_null() {
        Err(last("OpenThreadToken"))
    } else {
        Ok(Owned(token))
    };
    // The thread is itself again BEFORE anything else is read.
    drop(reverting);
    let token = opened?;
    let mut level: i32 = 0;
    let mut written: u32 = 0;
    // SAFETY: the token is owned and valid; `level` is a 4-byte out value and the length passed is 4; `written` is valid.
    let ok = unsafe {
        GetTokenInformation(
            token.0,
            TokenImpersonationLevel,
            (&raw mut level).cast(),
            4,
            &raw mut written,
        )
    };
    if ok == 0 {
        return Err(last("GetTokenInformation"));
    }
    if level == SecurityAnonymous {
        return Err(CallError {
            call: "anonymous token",
            code: 0,
        });
    }
    user_of_token(&token)
}

/// The user of the token of this very process.
///
/// # Errors
/// [`CallError`] when the system refuses.
pub fn own_user_sid() -> Result<Sid, CallError> {
    // SAFETY: `GetCurrentProcess` returns a pseudo handle that needs no closing and is valid for this process.
    let me = unsafe { GetCurrentProcess() };
    user_of_process_handle(me)
}

/// The user of the token of the process behind `process` (a handle that stays valid for the call).
fn user_of_process_handle(process: HANDLE) -> Result<Sid, CallError> {
    let mut token: HANDLE = std::ptr::null_mut();
    // SAFETY: `process` is valid for the call (the caller owns it or it is the pseudo handle); `token` is a valid out pointer.
    let ok = unsafe { OpenProcessToken(process, TOKEN_QUERY, &raw mut token) };
    if ok == 0 || token.is_null() {
        return Err(last("OpenProcessToken"));
    }
    user_of_token(&Owned(token))
}

/// The user of an open token (`TOKEN_QUERY` access).
fn user_of_token(token: &Owned) -> Result<Sid, CallError> {
    let mut needed: u32 = 0;
    // SAFETY: the token is owned and valid; a null buffer with length 0 is the documented way to ask for the length; `needed` is valid.
    let first = unsafe {
        GetTokenInformation(token.0, TokenUser, std::ptr::null_mut(), 0, &raw mut needed)
    };
    // SAFETY: only reads the thread-local error code of the call above.
    let code = unsafe { GetLastError() };
    if first != 0 || code != ERROR_INSUFFICIENT_BUFFER || needed == 0 || needed > 4096 {
        return Err(CallError {
            call: "GetTokenInformation",
            code,
        });
    }
    // A buffer of `u64` words: the structure needs pointer alignment, a byte buffer has none.
    let words = (needed as usize).div_ceil(8);
    let mut buffer = vec![0_u64; words];
    // SAFETY: the buffer holds at least `needed` bytes (`words * 8 >= needed`) and is aligned to 8; the length passed is the one asked for.
    let ok = unsafe {
        GetTokenInformation(
            token.0,
            TokenUser,
            buffer.as_mut_ptr().cast(),
            needed,
            &raw mut needed,
        )
    };
    if ok == 0 {
        return Err(last("GetTokenInformation"));
    }
    // SAFETY: the call succeeded, so the buffer starts with a `TOKEN_USER` whose `Sid` points INSIDE the same buffer; the buffer is
    // aligned to 8 and lives until the end of this function; the pointer is read once.
    let sid = unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    // The identifier must lie inside the `needed` bytes the system wrote, not only inside the allocation.
    copy_sid(
        sid,
        buffer.as_ptr() as usize,
        (needed as usize).min(words * 8),
    )
}
