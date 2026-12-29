//! The boot clock of the Windows family.
//!
//! Pattern: Value Object + pure function - a `Look` is what the system said at one moment (the per-boot counter and the interrupt time in
//! 100 ns units); `boot_id_of` and `agree` are pure, so every rule runs on every platform. Only `look_now` and `read_now` are Windows only.
//!
//! The boot id is the per-boot COUNTER the system keeps (read through `fs-os-windows-calls`): the same for every look of one boot, higher
//! after every reboot. No id is derived from a clock and none is guessed: a counter that cannot be read, or is 0, gives no boot id, and the
//! part refuses. The ticks are the interrupt time, which counts the time of suspend. Two looks that disagree answer nothing.

use std::time::Duration;

pub use fs_core_time::{BootId, Ticks};

/// What the system said at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// The per-boot counter of the system (0 means: not there).
    pub counter: u32,
    /// The interrupt time in units of 100 ns (counts the time of suspend).
    pub interrupt_100ns: u64,
}

/// The boot id of one look: `w` and the counter. `None` when the counter is 0.
#[must_use]
pub fn boot_id_of(look: &Look) -> Option<BootId> {
    if look.counter == 0 {
        return None;
    }
    BootId::parse(&format!("w{}", look.counter)).ok()
}

/// The ticks of one look: the interrupt time, suspend included.
#[must_use]
pub fn ticks_of(look: &Look) -> Ticks {
    Ticks::since_boot(Duration::from_nanos(
        look.interrupt_100ns.saturating_mul(100),
    ))
}

/// The id and the ticks of two looks of one moment, or `None` when the two looks disagree on the counter or the second look has less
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
