//! The boot clock of the Windows family.
//!
//! Pattern: Value Object + pure function - a `Look` is what the system said at one moment (the per-boot counter and the interrupt time in
//! 100 ns units); `boot_id_of` and `agree` are pure, so every rule runs on every platform. Only `look_now` and `read_now` are Windows only.
//!
//! The boot id is the per-boot COUNTER the system keeps (read through `fs-os-windows-calls`): the same for every look of one boot, higher
//! after every reboot. No id is derived from a clock and none is guessed: a counter that cannot be read, or is 0, gives no boot id, and the
//! part refuses. The ticks are the interrupt time, which counts the time of suspend. Two looks that disagree answer nothing.

#[cfg(windows)]
mod now;
mod rules;

#[cfg(windows)]
pub use now::{look_now, read_now};
pub use rules::{BootId, Look, Ticks, agree, boot_id_of, ticks_of};
