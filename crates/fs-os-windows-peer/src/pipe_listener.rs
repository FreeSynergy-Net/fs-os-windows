//! The listening side: a pipe name held by a first instance, one waiting instance at a time.
//!
//! Pattern: Factory + RAII - `listen` makes the first instance (the system refuses it when the name is taken: that is the lock that
//! says who owns the name); `accept` waits on the waiting instance, and when a client came, makes the next waiting instance BEFORE it
//! hands out the connected one, so the name is never free between two clients. Dropping the listener closes the waiting instance.

use std::io;
use std::os::windows::io::{AsHandle, OwnedHandle};
use std::sync::Mutex;
use std::time::Duration;

use fs_core_os::sealed::Sealed;
use fs_core_os::{Answer, Link, Listener, Listening, Refusal, RefusedReason};
use fs_os_windows_calls::{
    CallError, accept_pipe_client, create_pipe_server, disconnect_pipe_client,
};

use crate::pipe_stream::PipeStream;

/// The refusal for a failed creation of the first instance.
fn refusal_of(error: CallError) -> Refusal {
    if error.is_name_taken() {
        Refusal::Refused(RefusedReason::Busy)
    } else if error.call == "pipe name" {
        Refusal::Refused(RefusedReason::TooLarge)
    } else {
        Refusal::Refused(RefusedReason::Unlookable)
    }
}

struct PipeListening {
    leaf: String,
    waiting: Mutex<OwnedHandle>,
}

impl Sealed for PipeListening {}

impl Listening for PipeListening {
    fn accept(&self, wait: Duration) -> io::Result<Option<Link>> {
        let mut waiting = self
            .waiting
            .lock()
            .map_err(|_| io::Error::other("the listener lock is poisoned"))?;
        let connected = accept_pipe_client(waiting.as_handle(), wait).map_err(io::Error::other)?;
        if !connected {
            return Ok(None);
        }
        let next = match create_pipe_server(&self.leaf, false) {
            Ok(next) => next,
            Err(error) => {
                // The client is dropped, never kept: a connected instance left as the waiting one would be handed out again by the next
                // accept (the system answers "already connected" as a connection).
                let _ = disconnect_pipe_client(waiting.as_handle());
                return Err(io::Error::other(error));
            }
        };
        let taken = std::mem::replace(&mut *waiting, next);
        Ok(Some(Link::new(Box::new(PipeStream::new(taken)))))
    }
}

/// Starts listening at `leaf`: the first instance, for this user alone, remote clients refused.
///
/// # Errors
/// `Refused(Busy)` when the name is taken, `Refused(TooLarge)` for a name that is too long, `Refused(Unlookable)` otherwise.
pub(crate) fn listen_at(leaf: String) -> Answer<Listener> {
    let first = create_pipe_server(&leaf, true).map_err(refusal_of)?;
    Ok(Listener::new(Box::new(PipeListening {
        leaf,
        waiting: Mutex::new(first),
    })))
}
