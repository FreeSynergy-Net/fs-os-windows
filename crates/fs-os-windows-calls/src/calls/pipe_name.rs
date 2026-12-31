//! The name of a pipe: a plain leaf under the system's pipe folder, never a path the caller builds.
//!
//! Pattern: Value Object check - only `[A-Za-z0-9._-]`, 1 to 128 characters, so no separator, no `..`, no remote host can be named.

use crate::CallError;

/// The longest leaf of a pipe name.
pub const MAX_PIPE_NAME: usize = 128;

/// `\\.\pipe\<leaf>` as a NUL-terminated wide string, or an error when the leaf is not plain.
pub(super) fn pipe_path(leaf: &str) -> Result<Vec<u16>, CallError> {
    let plain = !leaf.is_empty()
        && leaf.len() <= MAX_PIPE_NAME
        && leaf != "."
        && leaf != ".."
        && leaf
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'));
    if !plain {
        return Err(CallError {
            call: "pipe name",
            code: 0,
        });
    }
    Ok(format!(r"\\.\pipe\{leaf}")
        .encode_utf16()
        .chain([0])
        .collect())
}
