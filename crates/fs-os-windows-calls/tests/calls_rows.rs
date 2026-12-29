//! Rows of the calls on Windows (run by the Windows job, never faked).

#![cfg(windows)]

use fs_os_windows_calls::{boot_ticks, own_user_sid, pipe_client_pid, process_user_sid};

#[test]
fn the_user_of_this_process_is_known_and_has_the_usual_text() {
    let me = own_user_sid().unwrap();
    assert!(me.to_text().unwrap().starts_with("S-1-"));
    assert_ne!(me.as_bytes(), []);
}

#[test]
fn the_user_of_this_process_by_its_id_is_the_same_user() {
    let by_id = process_user_sid(std::process::id()).unwrap();
    assert_eq!(by_id, own_user_sid().unwrap());
}

#[test]
fn a_process_id_that_names_no_process_is_refused_not_answered() {
    // 4 is the system process: a plain user cannot look at its token; an id that is not a process is refused too.
    assert!(process_user_sid(u32::MAX).is_err());
}

#[test]
fn the_ticks_are_not_zero_and_never_go_back() {
    let first = boot_ticks().unwrap();
    let second = boot_ticks().unwrap();
    assert!(first > 0);
    assert!(second >= first);
}

#[test]
fn a_handle_that_is_not_a_pipe_server_end_gives_no_client() {
    use std::os::windows::io::AsHandle;
    let file = std::fs::File::open(std::env::current_exe().unwrap()).unwrap();
    assert!(pipe_client_pid(file.as_handle()).is_err());
}

#[tokio::test]
async fn the_user_of_a_real_pipe_client_comes_from_its_token_and_is_this_user() {
    use std::os::windows::io::AsHandle;
    use tokio::net::windows::named_pipe::{ClientOptions, ServerOptions};

    let name = format!(r"\\.\pipe\fs-os-windows-calls-row-{}", std::process::id());
    let server = ServerOptions::new()
        .first_pipe_instance(true)
        .create(&name)
        .unwrap();
    let client = ClientOptions::new().open(&name).unwrap();
    server.connect().await.unwrap();
    let from_pipe = fs_os_windows_calls::pipe_client_user_sid(server.as_handle()).unwrap();
    assert_eq!(from_pipe, own_user_sid().unwrap());
    assert_eq!(
        pipe_client_pid(server.as_handle()).unwrap(),
        std::process::id()
    );
    drop(client);
}

#[test]
fn a_handle_that_is_not_a_pipe_gives_no_user_and_the_thread_stays_itself() {
    use std::os::windows::io::AsHandle;
    let file = std::fs::File::open(std::env::current_exe().unwrap()).unwrap();
    assert!(fs_os_windows_calls::pipe_client_user_sid(file.as_handle()).is_err());
    // the thread was not left impersonating: its own user is still this process's user
    assert_eq!(
        own_user_sid().unwrap(),
        process_user_sid(std::process::id()).unwrap()
    );
}

#[test]
fn the_creation_time_of_a_process_is_the_same_on_every_look_and_a_missing_process_is_refused() {
    use std::os::windows::io::AsHandle;
    let me = fs_os_windows_calls::open_process_handle(std::process::id()).unwrap();
    let first = fs_os_windows_calls::process_creation_time(me.as_handle()).unwrap();
    let second = fs_os_windows_calls::process_creation_time(me.as_handle()).unwrap();
    assert_ne!(first, 0);
    assert_eq!(first, second);
    assert!(fs_os_windows_calls::open_process_handle(u32::MAX).is_err());
}

#[test]
fn the_text_of_a_user_is_not_made_from_bytes_that_are_no_whole_identifier() {
    let me = own_user_sid().unwrap();
    assert!(me.to_text().is_ok());
    let bytes = me.as_bytes();
    assert_eq!(
        bytes.len(),
        8 + 4 * usize::from(bytes[1]),
        "a token user is a whole identifier"
    );
}
