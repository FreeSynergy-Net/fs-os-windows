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

mod pipe_rows {
    use std::os::windows::io::AsHandle;
    use std::time::Duration;

    use fs_os_windows_calls::{
        accept_pipe_client, connect_pipe, create_pipe_server, disconnect_pipe_client, own_user_sid,
        pipe_client_pid, pipe_client_user_sid, pipe_flush, pipe_owner_sid, pipe_read,
        pipe_server_pid, pipe_write, tick_count_millis,
    };

    fn leaf(row: &str) -> String {
        format!("fs-os-windows-calls-{row}-{}", std::process::id())
    }

    #[test]
    fn the_ticks_in_milliseconds_are_not_zero_and_never_go_back() {
        let first = tick_count_millis();
        let second = tick_count_millis();
        assert!(first > 0);
        assert!(second >= first);
    }

    #[test]
    fn a_client_and_a_server_talk_and_each_knows_the_other() {
        let name = leaf("talk");
        let server = create_pipe_server(&name, true).unwrap();
        let client = std::thread::scope(|scope| {
            let connect = scope.spawn(|| connect_pipe(&name).unwrap());
            assert!(accept_pipe_client(server.as_handle(), Duration::from_secs(10)).unwrap());
            connect.join().unwrap()
        });
        assert_eq!(
            pipe_client_pid(server.as_handle()).unwrap(),
            std::process::id()
        );
        assert_eq!(
            pipe_server_pid(client.as_handle()).unwrap(),
            std::process::id()
        );
        assert_eq!(
            pipe_client_user_sid(server.as_handle()).unwrap(),
            own_user_sid().unwrap()
        );
        assert_eq!(
            pipe_write(client.as_handle(), b"hello", None).unwrap(),
            Some(5)
        );
        let mut buffer = [0_u8; 16];
        let count = pipe_read(server.as_handle(), &mut buffer, None)
            .unwrap()
            .unwrap();
        assert_eq!(&buffer[..count], b"hello");
        assert_eq!(
            pipe_write(server.as_handle(), b"back", None).unwrap(),
            Some(4)
        );
        let count = pipe_read(client.as_handle(), &mut buffer, None)
            .unwrap()
            .unwrap();
        assert_eq!(&buffer[..count], b"back");
        pipe_flush(client.as_handle()).unwrap();
        drop(client);
        assert_eq!(
            pipe_read(server.as_handle(), &mut buffer, None).unwrap(),
            Some(0),
            "a closed client is the end of the stream"
        );
        disconnect_pipe_client(server.as_handle()).unwrap();
    }

    #[test]
    fn a_read_from_a_silent_peer_ends_at_its_limit_and_the_pipe_stays_usable() {
        let name = leaf("silent");
        let server = create_pipe_server(&name, true).unwrap();
        let client = std::thread::scope(|scope| {
            let connect = scope.spawn(|| connect_pipe(&name).unwrap());
            assert!(accept_pipe_client(server.as_handle(), Duration::from_secs(10)).unwrap());
            connect.join().unwrap()
        });
        let mut buffer = [0_u8; 8];
        let started = std::time::Instant::now();
        let answer = pipe_read(
            server.as_handle(),
            &mut buffer,
            Some(Duration::from_millis(200)),
        )
        .unwrap();
        assert_eq!(answer, None, "nothing came: the limit ended the read");
        assert!(started.elapsed() < Duration::from_secs(5));
        // The cancelled read left the pipe whole: a later write is read as usual.
        assert_eq!(
            pipe_write(client.as_handle(), b"late", Some(Duration::from_secs(5))).unwrap(),
            Some(4)
        );
        let count = pipe_read(
            server.as_handle(),
            &mut buffer,
            Some(Duration::from_secs(5)),
        )
        .unwrap()
        .unwrap();
        assert_eq!(&buffer[..count], b"late");
    }

    #[test]
    fn a_write_into_a_full_pipe_ends_at_its_limit() {
        let name = leaf("full");
        let server = create_pipe_server(&name, true).unwrap();
        let client = std::thread::scope(|scope| {
            let connect = scope.spawn(|| connect_pipe(&name).unwrap());
            assert!(accept_pipe_client(server.as_handle(), Duration::from_secs(10)).unwrap());
            connect.join().unwrap()
        });
        // Nobody reads the server end: the buffers fill and a write waits; the limit ends it.
        let block = vec![7_u8; 64 * 1024];
        let mut ended = false;
        for _ in 0..64 {
            if pipe_write(client.as_handle(), &block, Some(Duration::from_millis(300)))
                .unwrap()
                .is_none()
            {
                ended = true;
                break;
            }
        }
        assert!(
            ended,
            "a pipe nobody reads must stop taking writes at the limit"
        );
    }

    #[test]
    fn an_accept_without_a_client_ends_at_its_limit() {
        let server = create_pipe_server(&leaf("limit"), true).unwrap();
        let started = std::time::Instant::now();
        assert!(!accept_pipe_client(server.as_handle(), Duration::from_millis(200)).unwrap());
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn a_taken_name_is_refused_for_a_first_instance_and_allowed_for_another() {
        let name = leaf("taken");
        let first = create_pipe_server(&name, true).unwrap();
        let error = create_pipe_server(&name, true).unwrap_err();
        assert!(error.is_name_taken(), "{error}");
        let second = create_pipe_server(&name, false).unwrap();
        drop((first, second));
    }

    #[test]
    fn the_owner_of_a_pipe_is_the_user_who_made_it() {
        let server = create_pipe_server(&leaf("owner"), true).unwrap();
        let client = connect_pipe(&leaf("owner")).unwrap();
        assert_eq!(
            pipe_owner_sid(server.as_handle()).unwrap(),
            own_user_sid().unwrap()
        );
        assert_eq!(
            pipe_owner_sid(client.as_handle()).unwrap(),
            own_user_sid().unwrap()
        );
    }

    #[test]
    fn a_name_that_is_not_plain_is_refused_before_any_call() {
        for bad in ["", ".", "..", r"a\b", "a/b", "a b", "a:b", &"x".repeat(129)] {
            assert!(create_pipe_server(bad, true).is_err(), "{bad:?}");
            assert!(connect_pipe(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_pipe_that_does_not_exist_cannot_be_connected() {
        assert!(connect_pipe(&leaf("nobody")).is_err());
    }
}
