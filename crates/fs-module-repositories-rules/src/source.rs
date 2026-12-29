//! One source repository per crate name.
//!
//! Pattern: Registry (one map, one entry per crate name).

use std::collections::BTreeMap;

use crate::Refusal;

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
    /// `CrateSourceTaken` when the crate name already has a repository (also the same one: a name is listed once).
    pub fn add(&mut self, crate_name: &str, repository: &str) -> Result<(), Refusal> {
        if self.by_crate.contains_key(crate_name) {
            return Err(Refusal::CrateSourceTaken);
        }
        self.by_crate
            .insert(crate_name.to_owned(), repository.to_owned());
        Ok(())
    }

    /// The repository of a crate.
    #[must_use]
    pub fn repository_of(&self, crate_name: &str) -> Option<&str> {
        self.by_crate.get(crate_name).map(String::as_str)
    }
}
