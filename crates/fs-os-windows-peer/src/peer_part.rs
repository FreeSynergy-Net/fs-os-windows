//! The peer part on a named pipe.
//!
//! Pattern: Adapter - the part of the contract answered with `pipe_peer` and the calls of `fs-os-windows-calls`; every failure is a
//! refusal (`Unlookable` or `Gone`), never a guess and never "same user". The user is the token's, never the process id's.

use std::os::windows::io::AsHandle;

use fs_core_os::{
    Answer, OsBorrowed, OsHandle, PeerFacts, PeerPart, ProcessStart, Refusal, RefusedReason, UserId,
};
use fs_os_windows_calls::{
    open_process_handle, own_user_sid, process_creation_time, process_user_sid,
};

use crate::node::WindowsPeerNode;
use crate::pipe_peer;

fn refused(reason: RefusedReason) -> Refusal {
    Refusal::Refused(reason)
}

fn user_of(sid: &fs_os_windows_calls::Sid) -> Answer<UserId> {
    UserId::from_sid(sid.as_bytes()).ok_or_else(|| refused(RefusedReason::Unlookable))
}

impl PeerPart for WindowsPeerNode {
    fn peer_of(&self, end: OsBorrowed<'_>) -> Answer<PeerFacts> {
        let peer = pipe_peer(end).map_err(|_| refused(RefusedReason::Unlookable))?;
        let process = open_process_handle(peer.pid()).map_err(|_| refused(RefusedReason::Gone))?;
        let created = process_creation_time(process.as_handle())
            .map_err(|_| refused(RefusedReason::Unlookable))?;
        // The identity is the token the pipe gave; the process was opened by the process id, which may name a stranger by now (the client
        // ended and the id was reused). The opened process must be run by the same user as the pipe's token, else its start is not the
        // client's start: refused, as gone.
        let opened_user = process_user_sid(peer.pid()).map_err(|_| refused(RefusedReason::Gone))?;
        if opened_user != *peer.user() {
            return Err(refused(RefusedReason::Gone));
        }
        Ok(PeerFacts {
            user: user_of(peer.user())?,
            pid: peer.pid(),
            started: ProcessStart::from_raw(created),
        })
    }

    fn is_same_user(&self, peer: &PeerFacts) -> Answer<bool> {
        let me = own_user_sid().map_err(|_| refused(RefusedReason::Unlookable))?;
        Ok(peer.user == user_of(&me)?)
    }

    fn peer_process(&self, peer: &PeerFacts) -> Answer<OsHandle> {
        let process = open_process_handle(peer.pid).map_err(|_| refused(RefusedReason::Gone))?;
        let created = process_creation_time(process.as_handle())
            .map_err(|_| refused(RefusedReason::Unlookable))?;
        // The start of the process the id names NOW must be the start in the facts: another process under the same id is refused.
        if ProcessStart::from_raw(created) != peer.started {
            return Err(refused(RefusedReason::Gone));
        }
        Ok(process)
    }
}
