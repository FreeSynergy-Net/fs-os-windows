//! The security identifier of a user, as a value.
//!
//! Pattern: Value Object - a copy of the bytes of the identifier, compared by bytes; the system structure is never handed out.

/// A security identifier (the user of a token). Two identifiers are equal when their bytes are.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Sid(Vec<u8>);

impl Sid {
    /// Wraps the bytes of a valid identifier (only this crate makes one, from the system's answer).
    pub(crate) const fn from_bytes(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// The identifier as the usual text (`S-1-5-...`).
    ///
    /// # Errors
    /// [`crate::CallError`] when the system refuses to write it.
    pub fn to_text(&self) -> Result<String, crate::CallError> {
        crate::calls::sid_text(&self.0)
    }

    /// The bytes of the identifier.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}
