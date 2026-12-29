//! The server end of a named pipe: made for this user alone, and the wait for one client with an end.
//!
//! Pattern: Adapter (see the parent module). The pipe is byte mode, overlapped (so a wait can end), refuses remote clients, and its access
//! list names the user of this process only (a protected list with one entry), so no other user can connect even before the same-user rule of
//! the part looks. No handle is inherited.

use std::os::windows::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle};
use std::time::Duration;

use windows_sys::Win32::Foundation::{ERROR_PIPE_CONNECTED, INVALID_HANDLE_VALUE, LocalFree};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, PIPE_ACCESS_DUPLEX,
};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT,
};

use super::handle::last;
use super::overlapped::{Op, Started};
use super::pipe_name::pipe_path;
use crate::{CallError, own_user_sid};

/// The most instances of one pipe name.
const MAX_INSTANCES: u32 = 16;
/// The buffer of each direction.
const BUFFER: u32 = 64 * 1024;

/// Makes one server instance of the pipe `leaf` (`\\.\pipe\<leaf>`), for this user alone. `first` demands that no instance of the name
/// exists yet (the system refuses otherwise, see [`CallError::is_name_taken`]): the first server of a name always passes `true`, so nobody
/// can squat the name before it.
///
/// # Errors
/// [`CallError`] for a leaf that is not plain, an identifier that cannot be written, or a refusal of the system (also: the name is taken
/// while `first` is set).
pub fn create_pipe_server(leaf: &str, first: bool) -> Result<OwnedHandle, CallError> {
    let name = pipe_path(leaf)?;
    // The owner is this user too (not the default owner of an elevated process, often Administrators), so a client of the same user that
    // reads the owner of the pipe (`pipe_owner_sid`) sees its own user.
    let own = own_user_sid()?.to_text()?;
    let sddl: Vec<u16> = format!("O:{own}D:P(A;;GA;;;{own})")
        .encode_utf16()
        .chain([0])
        .collect();
    let mut descriptor = std::ptr::null_mut();
    // SAFETY: `sddl` is a NUL-terminated wide string that lives through the call; `descriptor` is a valid out pointer; the size out value is
    // not wanted (null). The system allocates the descriptor, freed below.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            SDDL_REVISION_1,
            &raw mut descriptor,
            std::ptr::null_mut(),
        )
    };
    if converted == 0 {
        return Err(last("ConvertStringSecurityDescriptorToSecurityDescriptorW"));
    }
    let attributes = SECURITY_ATTRIBUTES {
        nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>()).unwrap_or(0),
        lpSecurityDescriptor: descriptor,
        bInheritHandle: 0,
    };
    let open_mode = PIPE_ACCESS_DUPLEX
        | FILE_FLAG_OVERLAPPED
        | if first {
            FILE_FLAG_FIRST_PIPE_INSTANCE
        } else {
            0
        };
    // SAFETY: `name` is a NUL-terminated wide string and `attributes` points to a valid descriptor, both alive through the call; the other
    // arguments are values. The returned handle is checked below.
    let pipe = unsafe {
        CreateNamedPipeW(
            name.as_ptr(),
            open_mode,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            MAX_INSTANCES,
            BUFFER,
            BUFFER,
            0,
            &raw const attributes,
        )
    };
    let failure = (pipe == INVALID_HANDLE_VALUE).then(|| last("CreateNamedPipeW"));
    // SAFETY: the descriptor was allocated by the conversion above, is not used after this call and is freed exactly once.
    unsafe { LocalFree(descriptor.cast()) };
    if let Some(error) = failure {
        return Err(error);
    }
    // SAFETY: the handle was just returned by a successful call, is not invalid and is owned by nobody else; the owned handle closes it.
    Ok(unsafe { OwnedHandle::from_raw_handle(pipe.cast()) })
}

/// Waits up to `limit` until one client has connected to the server instance `pipe`. `Ok(true)` = connected (a client that connected before
/// this call counts), `Ok(false)` = the limit passed (the wait was cancelled and drained).
///
/// # Errors
/// [`CallError`] when the handle is not a server instance of a pipe or the system refuses.
pub fn accept_pipe_client(pipe: BorrowedHandle<'_>, limit: Duration) -> Result<bool, CallError> {
    let raw = pipe.as_raw_handle().cast();
    let mut operation = Op::new(raw)?;
    let started = {
        // SAFETY: the borrowed handle is alive for the whole call; the structure is boxed in `operation` and stays alive until `finish` returns.
        let ok = unsafe { ConnectNamedPipe(raw, operation.pointer()) };
        operation.started(ok)
    };
    match started {
        Started::Done => Ok(true),
        Started::Failed(code) if code == ERROR_PIPE_CONNECTED => Ok(true),
        Started::Failed(code) => Err(CallError {
            call: "ConnectNamedPipe",
            code,
        }),
        Started::Pending => Ok(operation.finish("ConnectNamedPipe", Some(limit))?.is_some()),
    }
}

/// Ends the connection of the server instance `pipe` so it can wait for another client.
///
/// # Errors
/// [`CallError`] when the handle is not a connected server instance.
pub fn disconnect_pipe_client(pipe: BorrowedHandle<'_>) -> Result<(), CallError> {
    // SAFETY: the borrowed handle is alive for the whole call.
    if unsafe { DisconnectNamedPipe(pipe.as_raw_handle().cast()) } == 0 {
        return Err(last("DisconnectNamedPipe"));
    }
    Ok(())
}
