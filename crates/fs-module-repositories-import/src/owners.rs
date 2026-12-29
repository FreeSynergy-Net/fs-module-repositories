//! The pinned crate owners list.
//!
//! Pattern: Adapter (the `[[pin]]` list into checked values).

use fs_module_repositories_rules::{CrateSources, check_owner};
use serde::Deserialize;

use crate::ImportRefused;

/// A crate whose owner is pinned to one repository (the security pin: crate to repository).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinnedOwner {
    /// The crate name as written.
    pub crate_name: String,
    /// The repository it is pinned to, as written (`Owner/name`).
    pub repository: String,
}

#[derive(Deserialize)]
struct File {
    #[serde(default, rename = "pin")]
    pins: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    name: String,
    repo: String,
}

/// Read the pinned owners list: every pin has a name and a repository, and no crate is pinned twice.
///
/// # Errors
/// `Unreadable`, `EmptyField` or `Duplicate`.
pub fn read_pinned_owners(text: &str) -> Result<Vec<PinnedOwner>, ImportRefused> {
    let file: File = toml::from_str(text).map_err(|_| ImportRefused::Unreadable)?;
    let mut seen = CrateSources::new();
    let mut pins = Vec::with_capacity(file.pins.len());
    for row in file.pins {
        if row.name.is_empty() || check_owner(true, Some(&row.repo)).is_err() {
            return Err(ImportRefused::EmptyField);
        }
        seen.add(&row.name, &row.repo)
            .map_err(|refusal| ImportRefused::from_rule(refusal, &row.name))?;
        pins.push(PinnedOwner {
            crate_name: row.name,
            repository: row.repo,
        });
    }
    Ok(pins)
}
