//! The connecting side: the other end must be a server of THIS user, checked before the first byte.
//!
//! Pattern: Guard - the pipe namespace is global, so another user may have made the name first. The pipe's own access list refuses
//! most of them (`NotTrusted` on access denied); the rest is caught by the token of the server process and by the owner of the pipe object,
//! which must both name this user.
//! The connection is dropped without a byte when it does not.

use fs_core_os::{Answer, Link, Refusal, RefusedReason};
use fs_os_windows_calls::{
    CallError, connect_pipe, own_user_sid, pipe_owner_sid, pipe_server_pid, process_user_sid,
};
use std::os::windows::io::AsHandle;

use crate::pipe_stream::PipeStream;

const ERROR_FILE_NOT_FOUND: u32 = 2;
const ERROR_ACCESS_DENIED: u32 = 5;
const ERROR_PIPE_BUSY: u32 = 231;

fn refusal_of(error: CallError) -> Refusal {
    Refusal::Refused(match error.code {
        ERROR_FILE_NOT_FOUND => RefusedReason::Gone,
        ERROR_ACCESS_DENIED => RefusedReason::NotTrusted,
        ERROR_PIPE_BUSY => RefusedReason::Busy,
        _ if error.call == "pipe name" => RefusedReason::TooLarge,
        _ => RefusedReason::Unlookable,
    })
}

/// Connects to the pipe at `leaf` and proves that its server runs as this user.
///
/// # Errors
/// `Refused(Gone)` when nobody listens, `Refused(NotTrusted)` when the server is another user's, `Refused(Busy)` when every instance
/// is taken, `Refused(Unlookable)` when the server's user cannot be read (never taken as "this user").
pub(crate) fn connect_at(leaf: &str) -> Answer<Link> {
    let handle = connect_pipe(leaf).map_err(refusal_of)?;
    let unlookable = |_| Refusal::Refused(RefusedReason::Unlookable);
    let server = pipe_server_pid(handle.as_handle()).map_err(unlookable)?;
    let theirs = process_user_sid(server).map_err(unlookable)?;
    let mine = own_user_sid().map_err(unlookable)?;
    // A process id may be reused between the two calls above; the owner of the pipe object is read from the handle itself and must be
    // this user too (an elevated server owns its pipes as the administrators group and is refused here, fail closed).
    let owner = pipe_owner_sid(handle.as_handle()).map_err(unlookable)?;
    if theirs != mine || owner != mine {
        return Err(Refusal::Refused(RefusedReason::NotTrusted));
    }
    Ok(Link::new(Box::new(PipeStream::new(handle))))
}
