//! The pure rules: a look, the boot id of a look, the ticks of a look, the agreement of two looks.
//!
//! Pattern: Value Object + pure function - a `Look` holds what the system said; the rules are plain functions.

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
