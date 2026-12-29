//! The target of a pin.
//!
//! Pattern: Specification (a value built only through its check; a sum type of the two targets).

use crate::{Refusal, check_commit, check_version};

/// What a pin points at: a commit OR a version, never both and never neither.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PinTarget {
    /// A commit id.
    Commit(String),
    /// A version.
    Version(String),
}

impl PinTarget {
    /// Build from the two optional fields of the pin.
    ///
    /// # Errors
    /// `PinTargetMissing`, `PinTargetBoth`, `CommitForm` for a malformed commit id, or `VersionForm` for a version that is not a semantic version.
    pub fn from_fields(commit: Option<&str>, version: Option<&str>) -> Result<Self, Refusal> {
        let commit = commit.filter(|text| !text.is_empty());
        let version = version.filter(|text| !text.is_empty());
        match (commit, version) {
            (None, None) => Err(Refusal::PinTargetMissing),
            (Some(_), Some(_)) => Err(Refusal::PinTargetBoth),
            (Some(id), None) => check_commit(id).map(|()| Self::Commit(id.to_owned())),
            (None, Some(text)) => check_version(text).map(|()| Self::Version(text.to_owned())),
        }
    }
}
