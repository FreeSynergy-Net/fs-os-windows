//! The rows that need a real Windows machine (they run in the `windows` workflow).
#![cfg(windows)]

use fs_os_windows_boot::read_now;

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
