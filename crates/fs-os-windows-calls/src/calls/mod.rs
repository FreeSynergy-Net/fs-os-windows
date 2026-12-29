//! The system calls. This directory is the ONLY module of the repo that allows `unsafe`.
//!
//! Pattern: Adapter - each function has a safe signature and holds the unsafe part inside: every handle is owned by `Owned` (closed in
//! `Drop`), every buffer length is asked of the system and checked before the buffer is read, every return value is checked before an
//! out value is used. A `SAFETY` comment stands on every `unsafe` block. Files: `handle` (the handle owner), `pipe` (the pipe client),
//! `clock` (ticks), `token` (users), `ident` (identifiers), `process` (a process handle and its creation time).

mod clock;
mod handle;
mod ident;
mod pipe;
mod process;
mod token;

pub use clock::boot_ticks;
pub(crate) use ident::sid_text;
pub use pipe::pipe_client_pid;
pub use process::{open_process_handle, process_creation_time};
pub use token::{own_user_sid, pipe_client_user_sid, process_user_sid};
