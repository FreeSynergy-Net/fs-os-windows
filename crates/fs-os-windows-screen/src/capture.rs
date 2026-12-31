//! The port that gives the pixels of the screen, and its real adapter.
//!
//! Pattern: Port + Adapter - `Capture` is the small port; `GdiCapture` calls the one unsafe crate of the family.

/// The capture gave no picture (the reason is of no use to a caller: it is never shown to a program).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failure;

/// The pixels of the whole screen.
pub trait Capture: Send + Sync {
    /// The width, the height and the RGBA bytes (top row first) of the whole screen, at most `max_pixels` pixels.
    ///
    /// # Errors
    /// `Failure` when no picture can be made or it is larger than `max_pixels`.
    fn virtual_screen(&self, max_pixels: u64) -> Result<(u32, u32, Vec<u8>), Failure>;
}

/// The real capture: GDI over all monitors, in per-monitor DPI awareness.
#[derive(Clone, Copy, Debug, Default)]
pub struct GdiCapture;

impl Capture for GdiCapture {
    fn virtual_screen(&self, max_pixels: u64) -> Result<(u32, u32, Vec<u8>), Failure> {
        let raw = fs_os_windows_calls::capture_virtual_screen(max_pixels).map_err(|_| Failure)?;
        Ok((raw.width, raw.height, raw.rgba))
    }
}
