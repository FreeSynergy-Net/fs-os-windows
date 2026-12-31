//! Reading and writing a pipe handle (both ends are overlapped; each call waits on an event of its own and ends only when the transfer has).
//!
//! Pattern: Adapter (see the parent module).

use std::os::windows::io::{AsRawHandle, BorrowedHandle};
use std::time::Duration;

use windows_sys::Win32::Foundation::{ERROR_BROKEN_PIPE, ERROR_PIPE_NOT_CONNECTED};
use windows_sys::Win32::Storage::FileSystem::{FlushFileBuffers, ReadFile, WriteFile};

use super::handle::last;
use super::overlapped::{Op, Started};
use crate::CallError;

/// The most bytes one call moves (the length goes to the system as a `u32`).
const MAX_CALL: usize = 1 << 20;

/// Reads at most `buffer.len()` bytes (at most 1 MiB); waits until some arrive, but at most `limit` (`None` = without end). `Ok(Some(0))` =
/// the other end closed (end of stream); `Ok(None)` = the limit passed: the read was cancelled and drained, nothing was read.
///
/// # Errors
/// [`CallError`] when the handle is no pipe end or the system refuses.
pub fn pipe_read(
    pipe: BorrowedHandle<'_>,
    buffer: &mut [u8],
    limit: Option<Duration>,
) -> Result<Option<usize>, CallError> {
    let raw = pipe.as_raw_handle().cast();
    let length = u32::try_from(buffer.len().min(MAX_CALL)).unwrap_or(0);
    let mut operation = Op::new(raw)?;
    // SAFETY: the handle is alive; `buffer` is valid for `length` bytes (never more than its length) and stays borrowed until `finish`
    // returns, which waits for the transfer to end even after a cancel; the structure is boxed in `operation`.
    let ok = unsafe {
        ReadFile(
            raw,
            buffer.as_mut_ptr().cast(),
            length,
            std::ptr::null_mut(),
            operation.pointer(),
        )
    };
    let started = operation.started(ok);
    let done = match started {
        Started::Failed(code) if code == ERROR_BROKEN_PIPE || code == ERROR_PIPE_NOT_CONNECTED => {
            return Ok(Some(0));
        }
        Started::Failed(code) => {
            return Err(CallError {
                call: "ReadFile",
                code,
            });
        }
        Started::Done | Started::Pending => operation.finish("ReadFile", limit),
    };
    match done {
        Ok(bytes) => Ok(bytes.map(|count| count as usize)),
        Err(error) if error.code == ERROR_BROKEN_PIPE || error.code == ERROR_PIPE_NOT_CONNECTED => {
            Ok(Some(0))
        }
        Err(error) => Err(error),
    }
}

/// Writes at most `data.len()` bytes (at most 1 MiB) and answers how many went; waits until the system has taken them, but at most `limit`
/// (`None` = without end). `Ok(None)` = the limit passed: the write was cancelled and drained, and how much of it went is not known, so the
/// caller must treat the stream as broken and drop it.
///
/// # Errors
/// [`CallError`] when the handle is no pipe end, the other end is gone, or the system refuses.
pub fn pipe_write(
    pipe: BorrowedHandle<'_>,
    data: &[u8],
    limit: Option<Duration>,
) -> Result<Option<usize>, CallError> {
    let raw = pipe.as_raw_handle().cast();
    let length = u32::try_from(data.len().min(MAX_CALL)).unwrap_or(0);
    let mut operation = Op::new(raw)?;
    // SAFETY: the handle is alive; `data` is valid for `length` bytes and stays borrowed until `finish` returns; the structure is boxed.
    let ok = unsafe {
        WriteFile(
            raw,
            data.as_ptr().cast(),
            length,
            std::ptr::null_mut(),
            operation.pointer(),
        )
    };
    let started = operation.started(ok);
    if let Started::Failed(code) = started {
        return Err(CallError {
            call: "WriteFile",
            code,
        });
    }
    Ok(operation
        .finish("WriteFile", limit)?
        .map(|count| count as usize))
}

/// Waits until the other end has read everything written.
///
/// # Errors
/// [`CallError`] when the handle is no pipe end or the other end is gone.
pub fn pipe_flush(pipe: BorrowedHandle<'_>) -> Result<(), CallError> {
    // SAFETY: the borrowed handle is alive for the whole call.
    if unsafe { FlushFileBuffers(pipe.as_raw_handle().cast()) } == 0 {
        return Err(last("FlushFileBuffers"));
    }
    Ok(())
}
