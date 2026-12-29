//! Rows of the link part of the Windows node, through the contract (`OsNode::link`), with real pipes, run by the Windows job.

#![cfg(windows)]

use std::io::{Read, Write};
use std::os::windows::io::OwnedHandle;
use std::thread;
use std::time::Duration;

use fs_core_os::{Link, LinkKind, ListenPlace, OsNode, PrivateFolder, Refusal, RefusedReason};
use fs_core_value::{CheckedName, ProviderName};
use fs_os_windows_peer::WindowsPeerNode;

/// A folder the contract asks for; a pipe does not use it, so any handle serves (the row proves that it is not used).
fn folder() -> PrivateFolder {
    let file = std::fs::File::open(std::env::current_exe().unwrap()).unwrap();
    PrivateFolder::new(OwnedHandle::from(file))
}

fn name(tag: &str) -> ProviderName {
    ProviderName::parse(&format!("row.link-{tag}-{}", std::process::id())).unwrap()
}

#[test]
fn the_kind_is_a_named_pipe() {
    assert_eq!(WindowsPeerNode.link().kind(), Ok(LinkKind::NamedPipe));
}

#[test]
fn a_connection_carries_bytes_both_ways_and_the_peer_is_this_process() {
    let node = WindowsPeerNode;
    let (folder, name) = (folder(), name("pair"));
    let place = ListenPlace::new(&folder, &name);
    let listener = node.link().listen(&place).unwrap();
    let server = thread::spawn(move || {
        let mut link: Link = listener
            .accept(Duration::from_secs(10))
            .unwrap()
            .expect("a client came");
        let mut got = [0_u8; 5];
        link.read_exact(&mut got).unwrap();
        link.write_all(b"world").unwrap();
        let facts = WindowsPeerNode.peer().peer_of(link.end()).unwrap();
        (got, facts.pid, WindowsPeerNode.peer().is_same_user(&facts))
    });
    let mut client = node.link().connect(&place).unwrap();
    client.write_all(b"hello").unwrap();
    let mut answer = [0_u8; 5];
    client.read_exact(&mut answer).unwrap();
    assert_eq!(&answer, b"world");
    let (got, pid, same) = server.join().unwrap();
    assert_eq!(&got, b"hello");
    assert_eq!(pid, std::process::id());
    assert_eq!(same, Ok(true));
}

#[test]
fn a_second_listener_on_a_taken_name_is_busy() {
    let node = WindowsPeerNode;
    let (folder, name) = (folder(), name("busy"));
    let place = ListenPlace::new(&folder, &name);
    let _first = node.link().listen(&place).unwrap();
    let second = node.link().listen(&place);
    assert_eq!(second.err(), Some(Refusal::Refused(RefusedReason::Busy)));
}

#[test]
fn the_name_is_free_again_when_the_listener_is_dropped() {
    let node = WindowsPeerNode;
    let (folder, name) = (folder(), name("again"));
    let place = ListenPlace::new(&folder, &name);
    drop(node.link().listen(&place).unwrap());
    assert!(node.link().listen(&place).is_ok());
}

#[test]
fn a_wait_without_a_client_ends_with_none() {
    let node = WindowsPeerNode;
    let (folder, name) = (folder(), name("quiet"));
    let place = ListenPlace::new(&folder, &name);
    let listener = node.link().listen(&place).unwrap();
    assert!(
        listener
            .accept(Duration::from_millis(200))
            .unwrap()
            .is_none()
    );
}

#[test]
fn a_second_client_is_served_after_the_first() {
    let node = WindowsPeerNode;
    let (folder, name) = (folder(), name("two"));
    let place = ListenPlace::new(&folder, &name);
    let listener = node.link().listen(&place).unwrap();
    let first = node.link().connect(&place).unwrap();
    assert!(listener.accept(Duration::from_secs(5)).unwrap().is_some());
    let second = node.link().connect(&place).unwrap();
    assert!(listener.accept(Duration::from_secs(5)).unwrap().is_some());
    drop((first, second));
}

#[test]
fn a_client_that_comes_before_the_next_instance_is_taken_is_busy_not_lost() {
    let node = WindowsPeerNode;
    let (folder, name) = (folder(), name("early"));
    let place = ListenPlace::new(&folder, &name);
    let _listener = node.link().listen(&place).unwrap();
    let _first = node.link().connect(&place).unwrap();
    // only one instance waits: the second client is told Busy and can try again after the accept
    assert_eq!(
        node.link().connect(&place).err(),
        Some(Refusal::Refused(RefusedReason::Busy))
    );
}

#[test]
fn nobody_listening_is_gone() {
    let node = WindowsPeerNode;
    let (folder, name) = (folder(), name("nobody"));
    let place = ListenPlace::new(&folder, &name);
    assert_eq!(
        node.link().connect(&place).err(),
        Some(Refusal::Refused(RefusedReason::Gone))
    );
}

#[test]
fn a_name_too_long_for_a_pipe_is_too_large() {
    let node = WindowsPeerNode;
    let folder = folder();
    let long = ProviderName::parse(&format!("a{}", "b".repeat(127))).unwrap();
    let place = ListenPlace::new(&folder, &long);
    assert_eq!(
        node.link().listen(&place).err(),
        Some(Refusal::Refused(RefusedReason::TooLarge))
    );
}

#[test]
fn a_zero_bound_is_refused_and_a_silent_peer_ends_a_read_at_the_bound() {
    let node = WindowsPeerNode;
    let (folder, name) = (folder(), name("bound"));
    let place = ListenPlace::new(&folder, &name);
    let listener = node.link().listen(&place).unwrap();
    let mut client = node.link().connect(&place).unwrap();
    let mut served = listener
        .accept(Duration::from_secs(5))
        .unwrap()
        .expect("a client came");
    assert_eq!(
        client
            .set_read_bound(Some(Duration::ZERO))
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::InvalidInput
    );
    assert_eq!(
        client
            .set_write_bound(Some(Duration::ZERO))
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::InvalidInput
    );
    client
        .set_read_bound(Some(Duration::from_millis(200)))
        .unwrap();
    let mut got = [0_u8; 1];
    // nobody writes: the read ends at the bound with a timeout, the stream is still usable
    assert_eq!(
        client.read(&mut got).unwrap_err().kind(),
        std::io::ErrorKind::TimedOut
    );
    served.write_all(b"x").unwrap();
    assert_eq!(client.read(&mut got).unwrap(), 1);
    client.set_read_bound(None).unwrap();
}
