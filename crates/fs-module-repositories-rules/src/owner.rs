//! The pinned crate owner.
//!
//! Pattern: Specification (one check function).

use crate::Refusal;

/// A crate owner that is pinned names the repository it is pinned for (the security pin is crate to repository).
///
/// # Errors
/// `OwnerNeedsRepository` when `pinned` and the repository is missing or empty.
pub fn check_owner(pinned: bool, repository: Option<&str>) -> Result<(), Refusal> {
    if pinned && repository.is_none_or(str::is_empty) {
        Err(Refusal::OwnerNeedsRepository)
    } else {
        Ok(())
    }
}
