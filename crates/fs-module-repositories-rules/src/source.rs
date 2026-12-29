//! One source repository per crate name.
//!
//! Pattern: Registry (one map, one entry per crate name).

use std::collections::BTreeMap;

use crate::Refusal;

/// The key of a crate name: cargo treats `-` and `_` as equal and names without regard to case.
fn normalise(crate_name: &str) -> String {
    crate_name.to_ascii_lowercase().replace('_', "-")
}

/// The crate sources: each crate name has exactly one repository that may release it.
#[derive(Clone, Debug, Default)]
pub struct CrateSources {
    by_crate: BTreeMap<String, String>,
}

impl CrateSources {
    /// An empty list.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a crate with its repository.
    ///
    /// # Errors
    /// `CrateSourceTaken` when the crate name already has a repository (also the same one: a name is listed once; `-` and `_` and letter case do not make a different name).
    pub fn add(&mut self, crate_name: &str, repository: &str) -> Result<(), Refusal> {
        let key = normalise(crate_name);
        if self.by_crate.contains_key(&key) {
            return Err(Refusal::CrateSourceTaken);
        }
        self.by_crate.insert(key, repository.to_owned());
        Ok(())
    }

    /// The repository of a crate.
    #[must_use]
    pub fn repository_of(&self, crate_name: &str) -> Option<&str> {
        self.by_crate
            .get(&normalise(crate_name))
            .map(String::as_str)
    }
}
