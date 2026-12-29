//! The pinned crate owners list.
//!
//! Pattern: Adapter (the `[[pin]]` list into checked values).

use fs_module_repositories_rules::{CrateSources, check_owner};
use serde::Deserialize;

use crate::ImportRefused;
use crate::shape::{check_crate_name, check_pinned_repository, check_size};

/// A crate whose owner is pinned to one repository (the security pin: crate to repository).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinnedOwner {
    /// The crate name as written.
    pub crate_name: String,
    /// The repository it is pinned to, as written (`FreeSynergy-Net/<repo>`).
    pub repository: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    #[allow(dead_code)]
    changed_by: Option<String>,
    #[serde(default, rename = "pin")]
    pins: Vec<Row>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    name: String,
    repo: String,
}

/// Read the pinned owners list. The known keys are `changed_by` (a note, ignored) and `[[pin]]` with `name` and `repo`; any other key refuses the
/// list. Every name is in the crate-name grammar, every repository is `FreeSynergy-Net/<repo>`, no crate is pinned twice, and the text is at
/// most `MAX_BYTES`.
///
/// # Errors
/// `TooLarge`, `Unreadable`, `NameForm`, `RepositoryForm`, `Duplicate` or the rule's own refusal.
pub fn read_pinned_owners(text: &str) -> Result<Vec<PinnedOwner>, ImportRefused> {
    check_size(text)?;
    let file: File = toml::from_str(text).map_err(|_| ImportRefused::Unreadable)?;
    let mut seen = CrateSources::new();
    let mut pins = Vec::with_capacity(file.pins.len());
    for row in file.pins {
        check_crate_name(&row.name)?;
        check_owner(true, Some(&row.repo))
            .map_err(|refusal| ImportRefused::from_rule(refusal, &row.name))?;
        check_pinned_repository(&row.repo)?;
        seen.add(&row.name, &row.repo)
            .map_err(|refusal| ImportRefused::from_rule(refusal, &row.name))?;
        pins.push(PinnedOwner {
            crate_name: row.name,
            repository: row.repo,
        });
    }
    Ok(pins)
}
