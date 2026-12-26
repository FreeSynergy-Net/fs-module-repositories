//! The standard kind entries: the kinds we already know, as data.
//!
//! Pattern: Data table + Factory - one function per entry, each a plain `KindEntry` with its fields set once; `standard_entries` lists
//! them in name order and `KindRegistry::with_standard` registers them as coming from a signed package of ours. Nothing here is code
//! that matches over kind names: the behaviour of a kind is these values and the format named in them (the format crates are separate;
//! a format name that has no crate yet is a card, not a guess).
//!
//! - `catalog`: a package or catalog repository we read (the crate index, a program catalog): an `https` address only, read only,
//!   signature required, refreshed daily. It widens nothing, so any contributor may add one like it.
//! - `disk`: a plain folder on this machine: a local path, a tree, written by the person. Any local path is trust, so it is ours only.
//! - `git`: a git repository, local or over `https` or `ssh`, a tree, written by the person. A local path and `ssh` are trust, so it is
//!   ours only. A self-hosted git at a local place is a further entry that allows a local server (a card, not a default).

use crate::address::AddressType;
use crate::entry::{KindEntry, Provenance, Refresh, Trust};
use crate::internet::Scheme;
use crate::kinds::{KindRefused, KindRegistry};

/// What `disk` and `git` add to the narrow default: the person writes to them.
const WRITABLE: Trust = Trust {
    writable: true,
    ..Trust::NARROW
};

/// The standard entries, in name order.
///
/// # Panics
/// Never: the entries are built from constants that the entry checks accept.
#[must_use]
pub fn standard_entries() -> Vec<KindEntry> {
    vec![catalog(), disk(), git()]
}

fn catalog() -> KindEntry {
    KindEntry::new(
        "catalog",
        &[AddressType::InternetAddress],
        Some("package-catalog"),
    )
    .and_then(|entry| entry.with_refresh(Refresh::Every(86_400)))
    .expect("the catalog entry is valid")
}

fn disk() -> KindEntry {
    KindEntry::new("disk", &[AddressType::LocalPath], Some("tree"))
        .expect("the disk entry is valid")
        .with_tree(true)
        .with_trust(WRITABLE)
}

fn git() -> KindEntry {
    KindEntry::new("git", &AddressType::ALL, Some("git"))
        .and_then(|entry| entry.with_schemes(&[Scheme::Https, Scheme::Ssh]))
        .expect("the git entry is valid")
        .with_tree(true)
        .with_trust(WRITABLE)
}

impl KindRegistry {
    /// The registry with the general entry and the standard entries, the latter as coming from a signed package of ours.
    ///
    /// # Errors
    /// [`KindRefused`] only if a standard name collided with the general entry (it cannot: a row proves it).
    pub fn with_standard() -> Result<Self, KindRefused> {
        let mut kinds = Self::new();
        for entry in standard_entries() {
            kinds.contribute(entry, Provenance::Ours)?;
        }
        Ok(kinds)
    }
}
