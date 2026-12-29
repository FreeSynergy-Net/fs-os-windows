//! Rows of the peer part of the Windows node, through the contract (`OsNode::peer`), with a real pipe.

#![cfg(windows)]

use std::os::windows::io::AsHandle;

use fs_core_os::{AwayReason, OsNode, ProcessStart, Refusal, RefusedReason};
use fs_os_windows_peer::WindowsPeerNode;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeServer, ServerOptions};

fn pipe_name(tag: &str) -> String {
    format!(r"\\.\pipe\fs-os-windows-part-{tag}-{}", std::process::id())
}

async fn talking_pair(tag: &str) -> NamedPipeServer {
    let name = pipe_name(tag);
    let mut server = ServerOptions::new()
        .first_pipe_instance(true)
        .create(&name)
        .unwrap();
    let mut client = ClientOptions::new().open(&name).unwrap();
    server.connect().await.unwrap();
    client.write_all(b"x").await.unwrap();
    let mut got = [0_u8; 1];
    server.read_exact(&mut got).await.unwrap();
    // the client end stays open for the row: leak it into the test's lifetime
    std::mem::forget(client);
    server
}

#[tokio::test]
async fn the_peer_of_a_pipe_is_this_user_in_this_process_and_the_process_can_be_proved() {
    let node = WindowsPeerNode;
    let server = talking_pair("ok").await;
    let facts = node.peer().peer_of(server.as_handle()).unwrap();
    assert_eq!(facts.pid, std::process::id());
    assert_eq!(node.peer().is_same_user(&facts), Ok(true));
    assert!(node.peer().peer_process(&facts).is_ok());
}

#[tokio::test]
async fn a_process_id_that_is_another_process_now_is_refused() {
    let node = WindowsPeerNode;
    let server = talking_pair("reuse").await;
    let mut facts = node.peer().peer_of(server.as_handle()).unwrap();
    facts.started = ProcessStart::from_raw(1);
    assert_eq!(
        node.peer().peer_process(&facts).map(|_| ()),
        Err(Refusal::Refused(RefusedReason::Gone))
    );
}

#[tokio::test]
async fn before_the_first_message_there_is_no_other_answer_and_a_non_pipe_handle_gives_no_facts() {
    let node = WindowsPeerNode;
    let name = pipe_name("early");
    let server = ServerOptions::new()
        .first_pipe_instance(true)
        .create(&name)
        .unwrap();
    let client = ClientOptions::new().open(&name).unwrap();
    server.connect().await.unwrap();
    // the system may give the token of a connected client before its first message: then the facts are this process and this user
    if let Ok(facts) = node.peer().peer_of(server.as_handle()) {
        assert_eq!(facts.pid, std::process::id());
        assert_eq!(node.peer().is_same_user(&facts), Ok(true));
    }
    drop(client);
    let file = std::fs::File::open(std::env::current_exe().unwrap()).unwrap();
    assert!(node.peer().peer_of(file.as_handle()).is_err());
}

#[test]
fn the_parts_not_built_yet_stay_away_with_their_own_words() {
    let node = WindowsPeerNode;
    assert_eq!(node.name(), "windows");
    // the boot clock is answered now: an id and ticks, or a refusal; never an `Away` (the family has a clock that counts suspend)
    match node.boot_clock().boot_ticks() {
        Ok((id, _ticks)) => assert!(id.as_str().starts_with('w')),
        Err(refusal) => assert!(matches!(refusal, Refusal::Refused(_))),
    }
    assert_eq!(
        node.privilege().can_ask(),
        Err(Refusal::Away(AwayReason::NotAnswered))
    );
}
