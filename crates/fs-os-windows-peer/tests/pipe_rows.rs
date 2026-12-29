//! Rows of the pipe peer with a real pipe (tokio's safe server and client), run by the Windows job.

#![cfg(windows)]

use std::os::windows::io::AsHandle;

use fs_os_windows_peer::pipe_peer;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::{ClientOptions, ServerOptions};

fn pipe_name(tag: &str) -> String {
    format!(r"\\.\pipe\fs-os-windows-peer-{tag}-{}", std::process::id())
}

#[tokio::test]
async fn after_the_first_message_the_client_is_this_user_and_this_process() {
    let name = pipe_name("ok");
    let mut server = ServerOptions::new()
        .first_pipe_instance(true)
        .create(&name)
        .unwrap();
    let mut client = ClientOptions::new().open(&name).unwrap();
    server.connect().await.unwrap();
    client.write_all(b"hello").await.unwrap();
    let mut got = [0_u8; 5];
    server.read_exact(&mut got).await.unwrap();
    let peer = pipe_peer(server.as_handle()).unwrap();
    assert_eq!(peer.pid(), std::process::id());
    assert!(peer.is_same_user().unwrap());
}

#[tokio::test]
async fn before_the_client_has_written_the_answer_is_a_refusal_or_the_same_user_never_another() {
    // Measured on the Windows runner: the system gives the token of a connected client even before its first message (the security
    // context is taken at connect). An older system may refuse; either way no other answer is possible.
    let name = pipe_name("early");
    let server = ServerOptions::new()
        .first_pipe_instance(true)
        .create(&name)
        .unwrap();
    let client = ClientOptions::new().open(&name).unwrap();
    server.connect().await.unwrap();
    if let Ok(peer) = pipe_peer(server.as_handle()) {
        assert_eq!(peer.pid(), std::process::id());
        assert!(peer.is_same_user().unwrap());
    }
    drop(client);
}

#[tokio::test]
async fn a_handle_that_is_not_a_pipe_gives_no_peer() {
    let file = std::fs::File::open(std::env::current_exe().unwrap()).unwrap();
    assert!(pipe_peer(file.as_handle()).is_err());
}

#[tokio::test]
async fn a_pipe_whose_client_has_closed_gives_no_peer_that_could_be_read_as_same_user() {
    let name = pipe_name("closed");
    let mut server = ServerOptions::new()
        .first_pipe_instance(true)
        .create(&name)
        .unwrap();
    let mut client = ClientOptions::new().open(&name).unwrap();
    server.connect().await.unwrap();
    client.write_all(b"x").await.unwrap();
    let mut got = [0_u8; 1];
    server.read_exact(&mut got).await.unwrap();
    drop(client);
    // Closed client: either refused, or (when the system still holds the token of the message) the same user, never another answer.
    if let Ok(peer) = pipe_peer(server.as_handle()) {
        assert!(peer.is_same_user().unwrap());
    }
}
