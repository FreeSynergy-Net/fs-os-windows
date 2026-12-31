//! Why a call gave no answer.
//!
//! Pattern: Value Object - the system code of the failing call and nothing else; no text of the system is kept.

use std::fmt;

/// A system call of this crate failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallError {
    /// The name of the call that failed (a fixed word of this crate).
    pub call: &'static str,
    /// The system error code (`GetLastError`), or 0 when the call gave a value that cannot be right.
    pub code: u32,
}

impl CallError {
    /// The system refused because the pipe name is already taken (a first instance was demanded) or all instances are busy.
    #[must_use]
    pub const fn is_name_taken(&self) -> bool {
        // ERROR_ACCESS_DENIED (5) is what `FILE_FLAG_FIRST_PIPE_INSTANCE` answers for a taken name; ERROR_PIPE_BUSY (231) for full instances.
        self.code == 5 || self.code == 231
    }
}

impl fmt::Display for CallError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{} failed with code {}", self.call, self.code)
    }
}

impl std::error::Error for CallError {}
