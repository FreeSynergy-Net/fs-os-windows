//! The system calls. This directory is the ONLY module of the repo that allows `unsafe`.
//!
//! Pattern: Adapter - each function has a safe signature and holds the unsafe part inside: every handle is owned by `Owned` (closed in
//! `Drop`), every buffer length is asked of the system and checked before the buffer is read, every return value is checked before an
//! out value is used. A `SAFETY` comment stands on every `unsafe` block. Files: `handle` (the handle owner), `pipe` (the pipe client's process id), `pipe_name`, `pipe_server` and `pipe_client` (a named pipe made, accepted and connected),
//! `clock` (ticks), `boot_counter` (the per-boot counter), `token` (users), `ident` (identifiers), `process` (a process handle and its creation time).

mod boot_counter;
mod clock;
mod handle;
mod ident;
mod overlapped;
mod pipe;
mod pipe_client;
mod pipe_io;
mod pipe_name;
mod pipe_server;
mod process;
mod token;

pub use boot_counter::{BOOT_COUNTER_KEY, BOOT_COUNTER_VALUE, boot_counter};
pub use clock::{boot_ticks, tick_count_millis};
pub(crate) use ident::sid_text;
pub use pipe::{pipe_client_pid, pipe_server_pid};
pub use pipe_client::connect_pipe;
pub use pipe_io::{pipe_flush, pipe_read, pipe_write};
pub use pipe_name::MAX_PIPE_NAME;
pub use pipe_server::{accept_pipe_client, create_pipe_server, disconnect_pipe_client};
pub use process::{open_process_handle, process_creation_time};
pub use token::{own_user_sid, pipe_client_user_sid, process_user_sid};
