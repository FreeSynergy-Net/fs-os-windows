//! The rows that need a real Windows machine (they run in the `windows` workflow). They name the source in the log, so the run shows
//! where the counter came from.
#![cfg(windows)]

use fs_os_windows_boot::read_now;
use fs_os_windows_calls::{BOOT_COUNTER_KEY, BOOT_COUNTER_VALUE, boot_counter};

#[test]
fn the_counter_of_the_system_is_there_and_not_zero() {
    let counter = boot_counter().expect("the per-boot counter is readable");
    eprintln!("boot counter source: HKLM\\{BOOT_COUNTER_KEY}\\{BOOT_COUNTER_VALUE} = {counter}");
    assert!(counter > 0);
}

#[test]
fn two_real_reads_of_one_boot_give_one_id_and_growing_ticks() {
    let (first_id, first_ticks) = read_now().expect("a real look");
    std::thread::sleep(std::time::Duration::from_millis(50));
    let (second_id, second_ticks) = read_now().expect("a real look");
    assert_eq!(first_id, second_id);
    assert!(second_ticks.elapsed() >= first_ticks.elapsed());
    assert!(
        first_ticks.elapsed().as_secs() < 100 * 24 * 3600,
        "an uptime of a hundred days would be a wrong unit"
    );
}
