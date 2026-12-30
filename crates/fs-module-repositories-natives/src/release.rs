//! The word `release.create`: a machine seat or a run creates a release record in the state draft, for the person that is accountable for it.
//!
//! The rules crate checks the form of the version and of the tag commit and the first state; the object host does the rest (the key of the
//! module, the seat, the ceiling, the owner). Nothing is stored here: the record is the host's, and it is the fact "this tag of this
//! repository is a release", never a verdict.
//!
//! Pattern: Capability (the module key of the host) over the rules crate; the word only forwards a row that passed the rules.

use fs_core_objects_host::{Created, ModuleKey, ObjectHost, Refusal as HostRefusal};
use fs_door_client::WriteGrant;
use fs_module_repositories_rules::{Refusal, check_commit, check_tag, check_version};

/// The kind of the release records in the sheet.
const KIND: &str = "Release";

/// Why a release was not created.
#[derive(Debug)]
pub enum CreateFault {
    /// A rule of this module refused the row (nothing reached the host).
    Rule(Refusal),
    /// The object host refused the write.
    Host(HostRefusal),
}

impl CreateFault {
    /// The stable code of the refusal, from the rule or from the host.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Rule(rule) => rule.code(),
            Self::Host(host) => host.code(),
        }
    }
}

/// Creates a release record of the sheet kind `Release` from `given` (field name as the host spells it - lower case words joined by `-`, e.g. `tag-commit` - and text), in the state `draft`: the state may be left out
/// or be `draft`; any other state is refused, because a release only moves forward by `advance`.
///
/// # Errors
/// `version-form`, `commit-form`, `tag-form` (the tag is `vX.Y.Z` or `<crate>-vX.Y.Z` and names the version) and `release-state-skipped` from the rules, and every refusal of the host's `module_create`.
pub async fn create_release(
    host: &ObjectHost,
    key: &ModuleKey,
    given: &[(String, String)],
    grant: &WriteGrant<'_>,
    now: i64,
) -> Result<Created, CreateFault> {
    let mut row: Vec<(String, String)> = Vec::with_capacity(given.len() + 1);
    for (name, value) in given {
        match name.as_str() {
            "version" => check_version(value).map_err(CreateFault::Rule)?,
            "tag-commit" => check_commit(value).map_err(CreateFault::Rule)?,
            "state" if value != "draft" => {
                return Err(CreateFault::Rule(Refusal::StateSkipped));
            }
            _ => {}
        }
        row.push((name.clone(), value.clone()));
    }
    let field = |name: &str| {
        given
            .iter()
            .find(|(field, _)| field == name)
            .map(|(_, value)| value.as_str())
    };
    if let Some(tag) = field("tag") {
        // A tag without the version it names is refused here, not left to the host.
        let version = field("version").ok_or(CreateFault::Rule(Refusal::TagForm))?;
        check_tag(tag, version).map_err(CreateFault::Rule)?;
    }
    if !row.iter().any(|(name, _)| name == "state") {
        row.push(("state".to_owned(), "draft".to_owned()));
    }
    host.module_create(KIND, key, &row, grant, now)
        .await
        .map_err(CreateFault::Host)
}
