//! The digest and commit id forms.
//!
//! Pattern: Specification (a value built only through its check).

use crate::Refusal;

/// A digest `sha256:` followed by 64 lowercase hex digits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digest(String);

fn is_hex(text: &str, len: usize) -> bool {
    text.len() == len
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

impl Digest {
    /// Check the form.
    ///
    /// # Errors
    /// `DigestForm` when it is not `sha256:` + 64 lowercase hex digits.
    pub fn parse(text: &str) -> Result<Self, Refusal> {
        match text.strip_prefix("sha256:") {
            Some(hex) if is_hex(hex, 64) => Ok(Self(text.to_owned())),
            _ => Err(Refusal::DigestForm),
        }
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Check a commit id: 40 (SHA-1) or 64 (SHA-256) lowercase hex digits.
///
/// # Errors
/// `CommitForm` otherwise.
pub fn check_commit(text: &str) -> Result<(), Refusal> {
    if is_hex(text, 40) || is_hex(text, 64) {
        Ok(())
    } else {
        Err(Refusal::CommitForm)
    }
}
