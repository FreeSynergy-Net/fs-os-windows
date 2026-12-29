//! The ticks since boot.
//!
//! Pattern: Adapter (see the parent module).

use windows_sys::Win32::System::WindowsProgramming::QueryInterruptTime;

use crate::CallError;

/// The ticks since boot in units of 100 ns, counting the time of suspend (the interrupt time of the system). Not a boot id.
///
/// # Errors
/// Never fails today (the call has no failure); the signature is a `Result` so a future change cannot break callers.
pub fn boot_ticks() -> Result<u64, CallError> {
    let mut ticks: u64 = 0;
    // SAFETY: `ticks` is a valid out pointer to a `u64`; the call has no other argument.
    unsafe { QueryInterruptTime(&raw mut ticks) };
    Ok(ticks)
}
