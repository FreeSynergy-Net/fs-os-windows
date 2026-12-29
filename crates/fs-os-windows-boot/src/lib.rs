//! The boot clock of the Windows family.
//!
//! Pattern: Value Object + pure function - a `Look` is what the system said at one moment (wall clock, tick count in milliseconds, interrupt
//! time in 100 ns units); `boot_id_of` and `agree` are pure, so every rule runs on every platform. Only `read_now` is Windows only.
//!
//! No boot id exists on Windows to read and none is faked: the id is the boot TIME (wall clock minus the tick count) rounded down to
//! `BOOT_BUCKET_SECONDS`. It is good only where a plan needs "this boot". Two looks that give different ids are `None` (the caller
//! refuses), never a made-up value. The ticks are the interrupt time, which counts the time of suspend.

use std::time::Duration;

pub use fs_core_time::{BootId, Ticks};

/// The coarse step of the boot time in seconds (ten minutes): a clock set by less than this does not change the id of one boot, and
/// two boots less than this apart on the wall clock are the one thing this id cannot tell (a plan that needs "this boot" must not
/// rely on that; the CHECKLIST names it).
pub const BOOT_BUCKET_SECONDS: u64 = 600;

/// What the system said at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// The wall clock in whole seconds since the Unix epoch.
    pub wall_seconds: u64,
    /// The milliseconds since the system started (the system tick count).
    pub tick_millis: u64,
    /// The interrupt time in units of 100 ns (counts the time of suspend).
    pub interrupt_100ns: u64,
}

/// The boot id of one look: `w` and the bucket number of the boot time. `None` when the tick count is after the wall clock (a wall
/// clock set before the start of the boot: no honest boot time).
#[must_use]
pub fn boot_id_of(look: &Look) -> Option<BootId> {
    let boot_seconds = look.wall_seconds.checked_sub(look.tick_millis / 1000)?;
    let bucket = boot_seconds / BOOT_BUCKET_SECONDS;
    BootId::parse(&format!("w{bucket}")).ok()
}

/// The ticks of one look: the interrupt time, suspend included.
#[must_use]
pub fn ticks_of(look: &Look) -> Ticks {
    Ticks::since_boot(Duration::from_nanos(
        look.interrupt_100ns.saturating_mul(100),
    ))
}

/// The id and the ticks of two looks of one moment, or `None` when the two looks disagree on the boot id or the second look has less
/// time than the first (the ticks never run backwards inside one boot).
#[must_use]
pub fn agree(first: &Look, second: &Look) -> Option<(BootId, Ticks)> {
    let id = boot_id_of(first)?;
    if boot_id_of(second)? != id {
        return None;
    }
    if second.interrupt_100ns < first.interrupt_100ns {
        return None;
    }
    Some((id, ticks_of(second)))
}

/// One look now.
///
/// # Errors
/// `None` when the wall clock is before the Unix epoch or a system read fails.
#[cfg(windows)]
#[must_use]
pub fn look_now() -> Option<Look> {
    let wall = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    let tick_millis = fs_os_windows_calls::tick_count_millis().ok()?;
    let interrupt_100ns = fs_os_windows_calls::boot_ticks().ok()?;
    Some(Look {
        wall_seconds: wall,
        tick_millis,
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
