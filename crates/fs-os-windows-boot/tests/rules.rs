//! The pure rules of the boot clock (run on every platform).

use fs_os_windows_boot::{Look, agree, boot_id_of, ticks_of};

fn look(counter: u32, seconds: u64) -> Look {
    Look {
        counter,
        interrupt_100ns: seconds * 10_000_000,
    }
}

#[test]
fn two_looks_of_one_boot_give_one_id() {
    let a = boot_id_of(&look(41, 100)).unwrap();
    let b = boot_id_of(&look(41, 3000)).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.as_str(), "w41");
}

#[test]
fn a_reboot_gives_another_id_however_close_in_time() {
    // the counter is one higher after a reboot, also when the reboot was seconds after the plan was signed
    assert_ne!(
        boot_id_of(&look(41, 3000)).unwrap(),
        boot_id_of(&look(42, 4)).unwrap()
    );
}

#[test]
fn a_counter_of_zero_is_no_boot_id() {
    assert!(boot_id_of(&look(0, 100)).is_none());
    assert!(agree(&look(0, 1), &look(0, 2)).is_none());
}

#[test]
fn looks_with_different_counters_refuse_never_guess() {
    assert!(agree(&look(41, 100), &look(42, 101)).is_none());
}

#[test]
fn the_ticks_count_the_interrupt_time_suspend_included() {
    assert_eq!(ticks_of(&look(7, 110)).elapsed().as_secs(), 110);
}

#[test]
fn ticks_never_run_backwards_inside_one_boot() {
    let first = look(7, 100);
    let mut second = look(7, 100);
    second.interrupt_100ns -= 1;
    assert!(agree(&first, &second).is_none());
}

#[test]
fn agreeing_looks_answer_the_id_and_the_ticks_of_the_second() {
    let (id, ticks) = agree(&look(7, 100), &look(7, 101)).unwrap();
    assert_eq!(id.as_str(), "w7");
    assert_eq!(ticks.elapsed().as_secs(), 101);
}
