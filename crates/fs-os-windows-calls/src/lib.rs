//! `fs-os-windows-calls`: the only place of the Windows family with `unsafe` code.
//!
//! Pattern: Facade over foreign system calls - a few safe functions and one value; every `unsafe` block lives in the module `calls`, the
//! only module that allows it, and each carries a `SAFETY` comment. Nothing else of this repo may have `unsafe` (`tests/unsafe_gate.rs`).
//! The crate is empty on every target but Windows.

#![cfg(windows)]
#![deny(unsafe_code)]
#![deny(missing_docs)]
#![warn(clippy::pedantic)]

#[allow(unsafe_code)]
mod calls;
mod error;
mod sid;

pub use calls::{
    BOOT_COUNTER_KEY, BOOT_COUNTER_VALUE, MAX_PIPE_NAME, accept_pipe_client, boot_counter,
    boot_ticks, connect_pipe, create_pipe_server, disconnect_pipe_client, open_process_handle,
    own_user_sid, pipe_client_pid, pipe_client_user_sid, pipe_flush, pipe_read, pipe_server_pid,
    pipe_write, process_creation_time, process_user_sid, tick_count_millis,
};
pub use error::CallError;
pub use sid::Sid;
