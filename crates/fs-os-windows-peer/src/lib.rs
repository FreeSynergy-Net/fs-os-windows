//! `fs-os-windows-peer`: who is at the other end of a named pipe.
//!
//! Pattern: Value Object (`PipePeer`) made by one function that asks the system through `fs-os-windows-calls`; fail closed: any step that
//! gives no answer is a refusal, and a refusal is never read as "same user". Safe code only.

#![cfg(windows)]

use std::os::windows::io::BorrowedHandle;

use fs_os_windows_calls::{CallError, Sid, own_user_sid, pipe_client_pid, pipe_client_user_sid};

/// The client of a named pipe, as the system measured it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PipePeer {
    pid: u32,
    user: Sid,
}

/// The pipe gave no peer (the handle is not a pipe server end, the client has not written yet or is gone, the token is unreadable or
/// anonymous). The reason is for the audit only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeerRefused(pub CallError);

impl PipePeer {
    /// The process id of the client (only a fact to show; the identity is the user, never the id).
    #[must_use]
    pub const fn pid(&self) -> u32 {
        self.pid
    }

    /// The user of the client.
    #[must_use]
    pub const fn user(&self) -> &Sid {
        &self.user
    }

    /// Whether the client is the user this process runs as.
    ///
    /// # Errors
    /// [`PeerRefused`] when the user of this process cannot be read (never answered as "same user").
    pub fn is_same_user(&self) -> Result<bool, PeerRefused> {
        Ok(own_user_sid().map_err(PeerRefused)? == self.user)
    }
}

/// The client of the named pipe whose SERVER end is `pipe`. Ask AFTER the first message was read from the pipe: the system gives the
/// token of a client only once it has written.
///
/// # Errors
/// [`PeerRefused`] for every case that gives no certain answer.
pub fn pipe_peer(pipe: BorrowedHandle<'_>) -> Result<PipePeer, PeerRefused> {
    let pid = pipe_client_pid(pipe).map_err(PeerRefused)?;
    let user = pipe_client_user_sid(pipe).map_err(PeerRefused)?;
    Ok(PipePeer { pid, user })
}
