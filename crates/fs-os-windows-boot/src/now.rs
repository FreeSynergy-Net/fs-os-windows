//! The reads of the real system (Windows only): one look now and the id and ticks from two looks.
//!
//! Pattern: Adapter - the system calls behind the pure `Look` value; the rules stay in `rules.rs`.

use crate::{BootId, Look, Ticks, agree};

/// One look now.
#[cfg(windows)]
#[must_use]
pub fn look_now() -> Option<Look> {
    let counter = fs_os_windows_calls::boot_counter().ok()?;
    let interrupt_100ns = fs_os_windows_calls::boot_ticks().ok()?;
    Some(Look {
        counter,
        interrupt_100ns,
    })
}

/// The boot id and the ticks from two looks of one moment (see [`agree`]).
#[cfg(windows)]
#[must_use]
pub fn read_now() -> Option<(BootId, Ticks)> {
    let first = look_now()?;
    let second = look_now()?;
    agree(&first, &second)
}
