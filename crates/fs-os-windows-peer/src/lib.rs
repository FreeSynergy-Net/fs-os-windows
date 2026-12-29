//! `fs-os-windows-peer`: who is at the other end of a named pipe.
//!
//! Pattern: Value Object (`PipePeer`) made by one function that asks the system through `fs-os-windows-calls`; fail closed: any step that
//! gives no answer is a refusal, and a refusal is never read as "same user". Safe code only.

#![cfg(windows)]

mod link_part;
mod node;
mod peer;
mod peer_part;
mod pipe_connect;
mod pipe_leaf;
mod pipe_listener;
mod pipe_stream;

pub use node::WindowsPeerNode;
pub use peer::{PeerRefused, PipePeer, pipe_peer};
