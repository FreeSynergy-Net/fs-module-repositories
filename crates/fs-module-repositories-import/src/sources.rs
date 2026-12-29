//! The crate sources list.
//!
//! Pattern: Adapter (the `[[crate]]` list into checked lines).

use fs_module_repositories_rules::CrateSources;
use serde::Deserialize;

use crate::ImportRefused;

/// One crate with the one repository that may release it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceLine {
    /// The crate name as written.
    pub crate_name: String,
    /// The repository address as written.
    pub repository: String,
}

#[derive(Deserialize)]
struct File {
    #[serde(default, rename = "crate")]
    crates: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    name: String,
    repository: String,
}

/// Read the crate sources list: every line has a name and a repository, and no crate is listed twice.
///
/// # Errors
/// `Unreadable`, `EmptyField` or `Duplicate`.
pub fn read_crate_sources(text: &str) -> Result<Vec<SourceLine>, ImportRefused> {
    let file: File = toml::from_str(text).map_err(|_| ImportRefused::Unreadable)?;
    let mut seen = CrateSources::new();
    let mut lines = Vec::with_capacity(file.crates.len());
    for row in file.crates {
        if row.name.is_empty() || row.repository.is_empty() {
            return Err(ImportRefused::EmptyField);
        }
        seen.add(&row.name, &row.repository)
            .map_err(|refusal| ImportRefused::from_rule(refusal, &row.name))?;
        lines.push(SourceLine {
            crate_name: row.name,
            repository: row.repository,
        });
    }
    Ok(lines)
}
