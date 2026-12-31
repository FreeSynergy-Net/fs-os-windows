//! Rows of the whole-screen capture on Windows (run by the Windows job on a real desktop, never faked).

#![cfg(windows)]

use std::sync::{Mutex, MutexGuard, PoisonError};

use fs_os_windows_calls::{capture_virtual_screen, gdi_object_count, process_handle_count};

const BIG: u64 = 1 << 32;

/// The counts are of the whole process: rows that capture run one after the other, or a capture of another row holds objects at the look.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn alone() -> MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

#[test]
fn a_real_capture_has_a_size_and_exactly_width_times_height_times_four_bytes() {
    let _alone = alone();
    let screen = capture_virtual_screen(BIG).unwrap();
    assert!(screen.width > 0);
    assert!(screen.height > 0);
    assert_eq!(
        screen.rgba.len() as u64,
        u64::from(screen.width) * u64::from(screen.height) * 4
    );
}

#[test]
fn every_pixel_of_a_capture_is_opaque() {
    let _alone = alone();
    let screen = capture_virtual_screen(BIG).unwrap();
    assert!(
        screen
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .all(|pixel| pixel[3] == 255)
    );
}

#[test]
fn a_cap_of_one_pixel_refuses_before_anything_is_taken() {
    let _alone = alone();
    let error = capture_virtual_screen(1).unwrap_err();
    assert_eq!(error.call, "capture_virtual_screen_size");
}

#[test]
fn a_cap_of_zero_refuses() {
    let _alone = alone();
    assert!(capture_virtual_screen(0).is_err());
}

#[test]
fn fifty_captures_leak_no_gdi_object_and_no_handle() {
    let _alone = alone();
    // One capture first: the first call may load libraries that hold their own objects.
    capture_virtual_screen(BIG).unwrap();
    let objects = gdi_object_count();
    let handles = process_handle_count().unwrap();
    for _ in 0..50 {
        capture_virtual_screen(BIG).unwrap();
    }
    assert_eq!(gdi_object_count(), objects);
    // The test harness may open a handle of its own between the two looks: a leak of one per call would be 50.
    assert!(process_handle_count().unwrap() < handles + 10);
}

#[test]
fn a_refused_capture_leaks_nothing_either() {
    let _alone = alone();
    let objects = gdi_object_count();
    for _ in 0..50 {
        assert!(capture_virtual_screen(1).is_err());
    }
    assert_eq!(gdi_object_count(), objects);
}
