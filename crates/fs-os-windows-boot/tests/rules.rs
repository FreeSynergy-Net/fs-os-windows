//! The pure rules of the boot clock (run on every platform).

use fs_os_windows_boot::{BOOT_BUCKET_SECONDS, Look, agree, boot_id_of, ticks_of};

const START: u64 = 1_800_000_000; // a boot time on the wall clock, in seconds

fn look(wall_after_boot: u64, interrupt_extra_100ns: u64) -> Look {
    Look {
        wall_seconds: START + wall_after_boot,
        tick_millis: wall_after_boot * 1000,
        interrupt_100ns: wall_after_boot * 10_000_000 + interrupt_extra_100ns,
    }
}

#[test]
fn two_looks_of_one_boot_give_one_id() {
    let a = boot_id_of(&look(100, 0)).unwrap();
    let b = boot_id_of(&look(3000, 0)).unwrap();
    assert_eq!(a, b);
    assert!(a.as_str().starts_with('w'));
}

#[test]
fn a_reboot_a_bucket_later_gives_another_id() {
    let first_boot = boot_id_of(&look(100, 0)).unwrap();
    let later = Look {
        wall_seconds: START + 100 + 2 * BOOT_BUCKET_SECONDS + 5,
        tick_millis: 5_000,
        interrupt_100ns: 50_000_000,
    };
    assert_ne!(first_boot, boot_id_of(&later).unwrap());
}

#[test]
fn a_wall_clock_set_back_by_a_bucket_refuses_never_guesses() {
    let first = look(100, 0);
    let mut second = look(200, 0);
    second.wall_seconds -= 2 * BOOT_BUCKET_SECONDS;
    assert!(agree(&first, &second).is_none());
}

#[test]
fn the_ticks_count_the_interrupt_time_suspend_included() {
    // the interrupt time ran 10 s more than the tick count would say (a suspend)
    let l = look(100, 10 * 10_000_000);
    assert_eq!(ticks_of(&l).elapsed().as_secs(), 110);
}

#[test]
fn a_tick_count_after_the_wall_clock_has_no_boot_time() {
    let l = Look {
        wall_seconds: 10,
        tick_millis: 20_000,
        interrupt_100ns: 0,
    };
    assert!(boot_id_of(&l).is_none());
}

#[test]
fn ticks_never_run_backwards_inside_one_boot() {
    let first = look(100, 0);
    let mut second = look(100, 0);
    second.interrupt_100ns -= 1;
    assert!(agree(&first, &second).is_none());
}

#[test]
fn agreeing_looks_answer_the_id_and_the_ticks_of_the_second() {
    let first = look(100, 0);
    let second = look(101, 0);
    let (id, ticks) = agree(&first, &second).unwrap();
    assert_eq!(id, boot_id_of(&first).unwrap());
    assert_eq!(ticks.elapsed().as_secs(), 101);
}
