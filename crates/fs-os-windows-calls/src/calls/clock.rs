//! The ticks since boot.
//!
//! Pattern: Adapter (see the parent module).

use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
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

/// The milliseconds since boot as the system counts them (coarse, about 10 to 16 ms). `now - tick_count_millis()` names "this boot" only
/// roughly: use it where a plan needs to say "this boot", never as a boot id and never faked as one.
#[must_use]
pub fn tick_count_millis() -> u64 {
    // SAFETY: the call has no argument and no failure.
    unsafe { GetTickCount64() }
}

/// The key of the per-boot counter the system keeps (the prefetcher counts the boots here).
pub const BOOT_COUNTER_KEY: &str =
    r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters";

/// The value under [`BOOT_COUNTER_KEY`] that holds the counter.
pub const BOOT_COUNTER_VALUE: &str = "BootId";

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// The per-boot counter of the system (`BootId` under [`BOOT_COUNTER_KEY`], a `REG_DWORD`): the same for every look of one boot, higher
/// after a reboot. This is the only source of a boot id this family reads from the system.
///
/// # Errors
/// The registry call failed (its code), or the counter is 0 (code 0): a counter that is not there is no boot id.
pub fn boot_counter() -> Result<u32, CallError> {
    let key = wide(BOOT_COUNTER_KEY);
    let name = wide(BOOT_COUNTER_VALUE);
    let mut value: u32 = 0;
    let mut size: u32 = 4;
    // SAFETY: `key` and `name` are NUL-terminated wide strings that outlive the call; `value` is a valid out buffer of 4 bytes and `size`
    // says 4; the flags allow only a `REG_DWORD`, so the system writes at most 4 bytes; no type out pointer is asked for.
    let code = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut value).cast(),
            &raw mut size,
        )
    };
    if code != 0 {
        return Err(CallError {
            call: "RegGetValueW",
            code,
        });
    }
    if value == 0 || size != 4 {
        return Err(CallError {
            call: "RegGetValueW",
            code: 0,
        });
    }
    Ok(value)
}
