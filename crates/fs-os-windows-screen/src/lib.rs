//! The screen part of the Windows family: a whole screen (all monitors).
//!
//! Pattern: Adapter + Port - `WindowsScreen` implements the contract's `ScreenPart` over a `Capture` (the pixels of the screen, real: GDI through
//! `fs-os-windows-calls`) and the trusted prompt the composition root of the host hands over. The person's consent is that prompt, so
//! `ask_consent` makes the proof and `consent_of` is never called. Nothing is captured before the contract's `grab` has spent the proof.
//! Windows of other programs are not taken here. Safe code only; Windows only (an empty crate elsewhere).

#![cfg(windows)]
#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod capture;
mod screen;

pub use capture::{Capture, Failure, GdiCapture};
pub use screen::{Clock, WHOLE_VIRTUAL_SCREEN, WindowsScreen};
