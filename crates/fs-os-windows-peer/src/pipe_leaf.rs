//! The name of the pipe of a program of this user.
//!
//! Pattern: Value derivation - the leaf is `fs-<security identifier of this user>-<provider name>`, never made from a folder path: the
//! pipe namespace is global, so the user is part of the name, and the other side still checks who owns the server (see `pipe_connect`).

use fs_core_os::{Answer, ListenPlace, Refusal, RefusedReason};
use fs_core_value::CheckedName;
use fs_os_windows_calls::{MAX_PIPE_NAME, own_user_sid};

/// The leaf of the pipe the place names, for this user.
///
/// # Errors
/// `Refused(Unlookable)` when the user of this process cannot be read; `Refused(TooLarge)` when the leaf is longer than a pipe name may be.
pub(crate) fn pipe_leaf(place: &ListenPlace<'_>) -> Answer<String> {
    let user = own_user_sid()
        .and_then(|sid| sid.to_text())
        .map_err(|_| Refusal::Refused(RefusedReason::Unlookable))?;
    let leaf = format!("fs-{user}-{}", place.name().as_str());
    if leaf.len() > MAX_PIPE_NAME {
        return Err(Refusal::Refused(RefusedReason::TooLarge));
    }
    Ok(leaf)
}
