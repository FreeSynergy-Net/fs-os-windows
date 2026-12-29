//! The system calls. This is the ONLY module of the repo that allows `unsafe`.
//!
//! Pattern: Adapter - each function has a safe signature and holds the unsafe part inside: every handle is owned by [`Owned`] (closed in
//! `Drop`), every buffer length is asked of the system and checked before the buffer is read, every return value is checked before an
//! out value is used. A `SAFETY` comment stands on every `unsafe` block.

use std::os::windows::io::{AsRawHandle, BorrowedHandle};

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_INSUFFICIENT_BUFFER, GetLastError, HANDLE, LocalFree,
};
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::{
    GetLengthSid, GetTokenInformation, IsValidSid, RevertToSelf, SecurityAnonymous, TOKEN_QUERY,
    TOKEN_USER, TokenImpersonationLevel, TokenUser,
};
use windows_sys::Win32::System::Pipes::{GetNamedPipeClientProcessId, ImpersonateNamedPipeClient};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentThread, OpenProcess, OpenProcessToken, OpenThreadToken,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::System::WindowsProgramming::QueryInterruptTime;

use crate::{CallError, Sid};

/// The code of the last failed call of this thread.
fn last(call: &'static str) -> CallError {
    // SAFETY: `GetLastError` reads a thread-local value and has no argument.
    let code = unsafe { GetLastError() };
    CallError { call, code }
}

/// A handle that this module closes in `Drop`, once.
struct Owned(HANDLE);

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: the handle was returned by a successful call, is not null, is owned by this value alone and is closed only here.
        unsafe { CloseHandle(self.0) };
    }
}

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

/// Copies the identifier at `sid` out of the buffer `[base, base + size)`; refuses a pointer outside the buffer or an invalid identifier.
fn copy_sid(sid: *mut core::ffi::c_void, base: usize, size: usize) -> Result<Sid, CallError> {
    let refuse = |call| CallError { call, code: 0 };
    let at = sid as usize;
    // The header of an identifier is 8 bytes (revision, count, authority): all of it must lie inside the written bytes BEFORE the system
    // reads it.
    if sid.is_null() || at < base || at.checked_add(8).is_none_or(|end| end > base + size) {
        return Err(refuse("TokenUser.Sid outside the buffer"));
    }
    // SAFETY: the 8 header bytes lie inside the buffer (checked above); `IsValidSid` reads the header and checks its revision.
    if unsafe { IsValidSid(sid) } == 0 {
        return Err(refuse("IsValidSid"));
    }
    // SAFETY: the identifier is valid (checked above), so `GetLengthSid` reads its own length.
    let length = unsafe { GetLengthSid(sid) } as usize;
    if length == 0 || at + length > base + size {
        return Err(refuse("GetLengthSid"));
    }
    // SAFETY: `[sid, sid + length)` lies inside the buffer (checked above) and the buffer is alive; the bytes are copied at once.
    let bytes = unsafe { std::slice::from_raw_parts(sid.cast::<u8>(), length) }.to_vec();
    Ok(Sid::from_bytes(bytes))
}

/// The text form of the identifier in `bytes`.
pub(crate) fn sid_text(bytes: &[u8]) -> Result<String, CallError> {
    // The system reads the identifier through a pointer: copy it into an aligned buffer first.
    let mut aligned = vec![0_u32; bytes.len().div_ceil(4)];
    // SAFETY: both ranges are `bytes.len()` bytes long and inside their own allocations (`aligned` is at least that long); no overlap.
    unsafe {
        std::ptr::copy_nonoverlapping(
            bytes.as_ptr(),
            aligned.as_mut_ptr().cast::<u8>(),
            bytes.len(),
        );
    }
    let sid = aligned.as_mut_ptr().cast::<core::ffi::c_void>();
    // SAFETY: `sid` points to an aligned copy that lives for the call; `IsValidSid` checks it before `ConvertSidToStringSidW` reads it.
    if unsafe { IsValidSid(sid) } == 0 {
        return Err(CallError {
            call: "IsValidSid",
            code: 0,
        });
    }
    let mut text: *mut u16 = std::ptr::null_mut();
    // SAFETY: the identifier is valid (checked above); `text` is a valid out pointer; on success the system allocates the text.
    let ok = unsafe { ConvertSidToStringSidW(sid, &raw mut text) };
    if ok == 0 || text.is_null() {
        return Err(last("ConvertSidToStringSidW"));
    }
    // SAFETY: on success `text` points to a NUL-terminated wide string allocated by the system; the length is found by scanning to the
    // NUL, the slice is read once and then the memory is released with `LocalFree`, as the documentation of the call says.
    unsafe {
        let mut length = 0;
        while *text.add(length) != 0 {
            length += 1;
        }
        let wide = std::slice::from_raw_parts(text, length);
        let result = String::from_utf16(wide).map_err(|_| CallError {
            call: "ConvertSidToStringSidW",
            code: 0,
        });
        LocalFree(text.cast());
        result
    }
}

/// The ticks since boot in units of 100 ns, counting the time of suspend (the interrupt time of the system). Not a boot id.
///
/// # Errors
/// Never fails today (the call has no failure); the signature is a `Result` so a future change cannot break callers.
pub fn boot_ticks() -> Result<u64, CallError> {
    let mut ticks: u64 = 0;
    // SAFETY: `ticks` is a valid out pointer to a `u64`; the call has no other argument.
    unsafe { QueryInterruptTime(&raw mut ticks) };
    Ok(ticks)
}
