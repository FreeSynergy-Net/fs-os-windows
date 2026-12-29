//! The identifier of a user: copied out of a token buffer, and written as text.
//!
//! Pattern: Adapter (see the parent module).

use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::{GetLengthSid, IsValidSid};

use super::handle::last;
use crate::{CallError, Sid};

/// Copies the identifier at `sid` out of the buffer `[base, base + size)`; refuses a pointer outside the buffer or an invalid identifier.
pub(super) fn copy_sid(
    sid: *mut core::ffi::c_void,
    base: usize,
    size: usize,
) -> Result<Sid, CallError> {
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
    // The bytes must be one whole identifier: at least the 8 header bytes and exactly 8 + 4 per sub-authority (the count is byte 1), so a
    // later constructor of `Sid` cannot make the system read past the end.
    if bytes.len() < 8 || bytes.len() != 8 + 4 * usize::from(bytes[1]) {
        return Err(CallError {
            call: "sid_text length",
            code: 0,
        });
    }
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
