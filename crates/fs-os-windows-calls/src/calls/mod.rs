//! The system calls. This directory is the ONLY module of the repo that allows `unsafe`.
//!
//! Pattern: Adapter - each function has a safe signature and holds the unsafe part inside: every handle is owned by `Owned` (closed in
//! `Drop`), every buffer length is asked of the system and checked before the buffer is read, every return value is checked before an
//! out value is used. A `SAFETY` comment stands on every `unsafe` block. Files: `handle` (the handle owner), `pipe` (the pipe client's process id), `pipe_name`, `pipe_server` and `pipe_client` (a named pipe made, accepted and connected),
//! `clock` (ticks), `token` (users), `ident` (identifiers), `process` (a process handle and its creation time), `gdi` (the owners of the GDI objects), `screen` (the pixels of the whole virtual screen by GDI).

mod clock;
mod gdi;
mod handle;
mod ident;
mod overlapped;
mod pipe;
mod pipe_client;
mod pipe_io;
mod pipe_name;
mod pipe_owner;
mod pipe_server;
mod process;
mod screen;
mod token;

pub use clock::{boot_ticks, tick_count_millis};
pub(crate) use ident::sid_text;
pub use pipe::{pipe_client_pid, pipe_server_pid};
pub use pipe_client::connect_pipe;
pub use pipe_io::{pipe_flush, pipe_read, pipe_write};
pub use pipe_name::MAX_PIPE_NAME;
pub use pipe_owner::pipe_owner_sid;
pub use pipe_server::{accept_pipe_client, create_pipe_server, disconnect_pipe_client};
pub use process::{open_process_handle, process_creation_time};
pub use screen::{RawScreen, capture_virtual_screen, gdi_object_count, process_handle_count};
pub use token::{own_user_sid, pipe_client_user_sid, process_user_sid};
