//! The owners of the GDI objects and of the thread's DPI awareness used by the screen capture.
//!
//! Pattern: Guard (RAII) - each owner gives its object back in `Drop`, so every exit leaves nothing behind. The caller declares them in the
//! order they are made; they drop in the reverse order: the selection first, then the bitmap, the memory context, the screen context, the awareness.

use std::ptr::null_mut;

use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, HBITMAP, HDC,
    HGDIOBJ, ReleaseDC, SelectObject,
};
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
};

use super::handle::last;
use crate::CallError;

/// The thread counts in real pixels of every monitor for the length of the guard; the old awareness comes back in `Drop`.
pub(super) struct Awareness(pub(super) DPI_AWARENESS_CONTEXT);

impl Awareness {
    pub(super) fn per_monitor() -> Result<Self, CallError> {
        // SAFETY: the argument is one of the documented pseudo handles; the call changes only the awareness of this thread.
        let old =
            unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        if old.is_null() {
            return Err(CallError {
                call: "SetThreadDpiAwarenessContext",
                code: 0,
            });
        }
        Ok(Self(old))
    }
}

impl Drop for Awareness {
    fn drop(&mut self) {
        // SAFETY: `self.0` is the context this call returned for this thread; setting it back is always allowed.
        unsafe { SetThreadDpiAwarenessContext(self.0) };
    }
}

/// The device context of the whole screen (`GetDC(null)`), given back with `ReleaseDC`.
pub(super) struct ScreenDc(pub(super) HDC);

impl ScreenDc {
    pub(super) fn get() -> Result<Self, CallError> {
        // SAFETY: a null window asks for the context of the whole screen; the result is checked for null.
        let dc = unsafe { GetDC(null_mut()) };
        if dc.is_null() {
            Err(last("GetDC"))
        } else {
            Ok(Self(dc))
        }
    }
}

impl Drop for ScreenDc {
    fn drop(&mut self) {
        // SAFETY: `self.0` came from `GetDC(null)`, is not null and is released only here.
        unsafe { ReleaseDC(null_mut(), self.0) };
    }
}

/// A memory device context, deleted in `Drop`.
pub(super) struct MemoryDc(pub(super) HDC);

impl MemoryDc {
    pub(super) fn compatible(screen: &ScreenDc) -> Result<Self, CallError> {
        // SAFETY: `screen.0` is a live context; the result is checked for null.
        let dc = unsafe { CreateCompatibleDC(screen.0) };
        if dc.is_null() {
            Err(last("CreateCompatibleDC"))
        } else {
            Ok(Self(dc))
        }
    }
}

impl Drop for MemoryDc {
    fn drop(&mut self) {
        // SAFETY: `self.0` came from `CreateCompatibleDC`, is not null and is deleted only here.
        unsafe { DeleteDC(self.0) };
    }
}

/// A bitmap, deleted in `Drop`.
pub(super) struct Bitmap(pub(super) HBITMAP);

impl Bitmap {
    pub(super) fn compatible(
        screen: &ScreenDc,
        width: i32,
        height: i32,
    ) -> Result<Self, CallError> {
        // SAFETY: `screen.0` is a live context (a colour bitmap, not a monochrome one); the result is checked for null.
        let bitmap = unsafe { CreateCompatibleBitmap(screen.0, width, height) };
        if bitmap.is_null() {
            Err(last("CreateCompatibleBitmap"))
        } else {
            Ok(Self(bitmap))
        }
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        // SAFETY: `self.0` came from `CreateCompatibleBitmap`, is not null, is not selected any more (the `Selection` dropped first) and is deleted only here.
        unsafe { DeleteObject(self.0) };
    }
}

/// The bitmap selected into a memory context; the old object is selected back (by `put_back` or, at the latest, in `Drop`).
pub(super) struct Selection {
    dc: HDC,
    old: HGDIOBJ,
    active: bool,
}

impl Selection {
    pub(super) fn select(memory: &MemoryDc, bitmap: &Bitmap) -> Result<Self, CallError> {
        // SAFETY: both are live and owned by the caller; the bitmap is selected into no other context.
        let old = unsafe { SelectObject(memory.0, bitmap.0) };
        if old.is_null() {
            return Err(CallError {
                call: "SelectObject",
                code: 0,
            });
        }
        Ok(Self {
            dc: memory.0,
            old,
            active: true,
        })
    }

    /// `GetDIBits` demands a bitmap that is selected into no context.
    pub(super) fn put_back(&mut self) {
        if self.active {
            // SAFETY: `dc` is still live (the memory context drops after this guard) and `old` is the object it gave back.
            unsafe { SelectObject(self.dc, self.old) };
            self.active = false;
        }
    }
}

impl Drop for Selection {
    fn drop(&mut self) {
        self.put_back();
    }
}
