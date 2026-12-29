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

impl fmt::Display for CallError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{} failed with code {}", self.call, self.code)
    }
}

impl std::error::Error for CallError {}
