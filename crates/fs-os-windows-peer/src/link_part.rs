//! The link part of the Windows node: a named pipe.
//!
//! Pattern: Adapter - the part of the contract answered with the leaf of the pipe (`pipe_leaf`), the listening side (`pipe_listener`)
//! and the connecting side (`pipe_connect`); the folder of the place is not used (a pipe has no folder, its name carries the user).

use fs_core_os::{Answer, Link, LinkKind, LinkPart, ListenPlace, Listener};

use crate::node::WindowsPeerNode;
use crate::pipe_connect::connect_at;
use crate::pipe_leaf::pipe_leaf;
use crate::pipe_listener::listen_at;

impl LinkPart for WindowsPeerNode {
    fn kind(&self) -> Answer<LinkKind> {
        Ok(LinkKind::NamedPipe)
    }

    fn listen(&self, place: &ListenPlace<'_>) -> Answer<Listener> {
        listen_at(pipe_leaf(place)?)
    }

    fn connect(&self, place: &ListenPlace<'_>) -> Answer<Link> {
        connect_at(&pipe_leaf(place)?)
    }
}
