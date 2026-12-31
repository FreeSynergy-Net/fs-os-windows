//! The pixels of the whole virtual screen (all monitors) by GDI.
//!
//! Pattern: Adapter (see the parent module) with Guards (`gdi`): every GDI object and the thread's DPI awareness is held by an owner that
//! gives it back in `Drop`, so every exit leaves nothing behind.

use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, DIB_RGB_COLORS, GetDIBits, SRCCOPY,
};
use windows_sys::Win32::System::Threading::{
    GR_GDIOBJECTS, GetCurrentProcess, GetGuiResources, GetProcessHandleCount,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    SYSTEM_METRICS_INDEX,
};

use super::gdi::{Awareness, Bitmap, MemoryDc, ScreenDc, Selection};
use super::handle::last;
use crate::CallError;

/// The picture of the whole virtual screen: RGBA, 8 bits a channel, the top row first, `rgba.len() == width * height * 4`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawScreen {
    /// The width in pixels of the virtual screen (all monitors).
    pub width: u32,
    /// The height in pixels.
    pub height: u32,
    /// The pixels; the alpha of every pixel is 255.
    pub rgba: Vec<u8>,
}

/// One number of the system; a size of zero is refused later by `sized`.
fn metric(index: SYSTEM_METRICS_INDEX) -> i32 {
    // SAFETY: `GetSystemMetrics` takes one number and has no pointer argument.
    unsafe { GetSystemMetrics(index) }
}

/// The size of the virtual screen in whole, and the buffer length of its RGBA, checked BEFORE anything is allocated.
fn sized(width: i32, height: i32, max_pixels: u64) -> Result<(u32, u32, usize), CallError> {
    let too_big = CallError {
        call: "capture_virtual_screen_size",
        code: 0,
    };
    let (w, h) = (
        u32::try_from(width).map_err(|_| too_big)?,
        u32::try_from(height).map_err(|_| too_big)?,
    );
    let pixels = u64::from(w).checked_mul(u64::from(h)).ok_or(too_big)?;
    if pixels == 0 || pixels > max_pixels {
        return Err(too_big);
    }
    let length = pixels.checked_mul(4).ok_or(too_big)?;
    let length = usize::try_from(length).map_err(|_| too_big)?;
    u32::try_from(length).map_err(|_| too_big)?;
    Ok((w, h, length))
}

/// The pixels of the virtual screen (all monitors) as RGBA, top row first, made in per-monitor DPI awareness (the old awareness of the
/// thread comes back) so no monitor is scaled or cut. The size is checked against `max_pixels` before any memory is taken.
///
/// Only a screen part calls this, and only after a spent proof of consent (`WindowsScreen::pixels_of`): a call from anywhere else would take
/// a picture without the person's yes. If a monitor changes between reading the metrics and the copy, the picture is cut at an edge, never larger
/// than the rectangle that was read.
///
/// # Errors
/// A `CallError` for a size of zero or above `max_pixels`, for a failing GDI call, or when the buffer cannot be taken.
pub fn capture_virtual_screen(max_pixels: u64) -> Result<RawScreen, CallError> {
    let _awareness = Awareness::per_monitor()?;
    let left = metric(SM_XVIRTUALSCREEN);
    let top = metric(SM_YVIRTUALSCREEN);
    let width = metric(SM_CXVIRTUALSCREEN);
    let height = metric(SM_CYVIRTUALSCREEN);
    let (w, h, length) = sized(width, height, max_pixels)?;
    let mut rgba: Vec<u8> = Vec::new();
    rgba.try_reserve_exact(length).map_err(|_| CallError {
        call: "capture_virtual_screen_memory",
        code: 0,
    })?;
    rgba.resize(length, 0);

    let screen = ScreenDc::get()?;
    let memory = MemoryDc::compatible(&screen)?;
    let bitmap = Bitmap::compatible(&screen, width, height)?;
    let mut selection = Selection::select(&memory, &bitmap)?;
    // SAFETY: the target is the memory context with the bitmap of exactly `width` x `height` selected; the source is the live screen context.
    let copied = unsafe {
        BitBlt(
            memory.0,
            0,
            0,
            width,
            height,
            screen.0,
            left,
            top,
            SRCCOPY | CAPTUREBLT,
        )
    };
    if copied == 0 {
        return Err(last("BitBlt"));
    }
    selection.put_back();

    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).unwrap_or(40),
            biWidth: width,
            biHeight: -height, // negative: top-down, the top row first
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: u32::try_from(length).unwrap_or(0),
            ..BITMAPINFOHEADER::default()
        },
        ..BITMAPINFO::default()
    };
    // SAFETY: `rgba` holds `width * height * 4` bytes, which is what a 32-bit top-down bitmap of this header takes; the bitmap is selected into
    // no context; `info` is a valid header without colour table (32 bits a pixel).
    let lines = unsafe {
        GetDIBits(
            screen.0,
            bitmap.0,
            0,
            h,
            rgba.as_mut_ptr().cast(),
            &raw mut info,
            DIB_RGB_COLORS,
        )
    };
    if lines <= 0 {
        return Err(last("GetDIBits"));
    }
    if lines.unsigned_abs() != h {
        return Err(CallError {
            call: "GetDIBits",
            code: 0,
        });
    }
    for pixel in rgba.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2); // BGRA -> RGBA
        pixel[3] = 255;
    }
    Ok(RawScreen {
        width: w,
        height: h,
        rgba,
    })
}

/// The GDI objects this process holds now (for a row that proves a capture gives every object back); 0 is a real answer (none held).
#[must_use]
pub fn gdi_object_count() -> u32 {
    // SAFETY: the current-process pseudo handle needs no closing; the flag is a documented value; the call has no failure to read.
    unsafe { GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS) }
}

/// The kernel handles this process holds now (for a row that proves a capture leaks none).
///
/// # Errors
/// A `CallError` when the system cannot count.
pub fn process_handle_count() -> Result<u32, CallError> {
    let mut count: u32 = 0;
    // SAFETY: the current-process pseudo handle needs no closing; `count` is a valid out pointer.
    let ok = unsafe { GetProcessHandleCount(GetCurrentProcess(), &raw mut count) };
    if ok == 0 {
        Err(last("GetProcessHandleCount"))
    } else {
        Ok(count)
    }
}
