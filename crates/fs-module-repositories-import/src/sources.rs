//! The crate sources list.
//!
//! Pattern: Adapter (the `[[crate]]` list into checked lines).

use fs_module_repositories_rules::CrateSources;
use serde::Deserialize;

use crate::ImportRefused;
use crate::shape::{check_crate_name, check_size, check_source_repository};

/// One crate with the one repository that may release it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceLine {
    /// The crate name as written.
    pub crate_name: String,
    /// The repository address as written.
    pub repository: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default, rename = "crate")]
    crates: Vec<Row>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    name: String,
    repository: String,
}

/// Read the crate sources list. The known keys are `[[crate]]` with `name` and `repository`; any other key refuses the list. Every name is in
/// the crate-name grammar, every repository is `https://github.com/FreeSynergy-Net/<repo>`, no crate is listed twice, and the text is at most
/// `MAX_BYTES`.
///
/// # Errors
/// `TooLarge`, `Unreadable`, `NameForm`, `RepositoryForm` or `Duplicate`.
pub fn read_crate_sources(text: &str) -> Result<Vec<SourceLine>, ImportRefused> {
    check_size(text)?;
    let file: File = toml::from_str(text).map_err(|_| ImportRefused::Unreadable)?;
    let mut seen = CrateSources::new();
    let mut lines = Vec::with_capacity(file.crates.len());
    for row in file.crates {
        check_crate_name(&row.name)?;
        check_source_repository(&row.repository)?;
        seen.add(&row.name, &row.repository)
            .map_err(|refusal| ImportRefused::from_rule(refusal, &row.name))?;
        lines.push(SourceLine {
            crate_name: row.name,
            repository: row.repository,
        });
    }
    Ok(lines)
}
