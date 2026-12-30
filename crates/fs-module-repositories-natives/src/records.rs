//! The words that create the other records of the module: `asset.create`, `pin.create`, `crate-source.create` and `crate-owner.create`.
//!
//! Each word runs the rules of its record before the host sees the row; the host does the rest (key, seat, ceiling, owner). A crate source is
//! unique per crate name: the word reads the crate sources the principal already owns and refuses a second repository for the same name.
//!
//! Pattern: Capability (the module key) over the rules crate; Specification (the rules decide, the word only forwards a row that passed).

use fs_core_objects_host::{Created, ModuleKey, ObjectHost, RecordRow};
use fs_door_client::WriteGrant;
use fs_module_repositories_rules::{CrateSources, Digest, PinTarget, Refusal, check_owner};

use crate::CreateFault;

/// The page size while the crate sources are read.
const PAGE: usize = 200;

fn text<'a>(given: &'a [(String, String)], name: &str) -> Option<&'a str> {
    given
        .iter()
        .find(|(field, _)| field == name)
        .map(|(_, value)| value.as_str())
}

/// The flag a row gives, spelled as the host reads it: `true` or `1`, `false` or `0`; a missing flag is false, any other text is refused.
fn flag(given: &[(String, String)], name: &str) -> Result<bool, CreateFault> {
    match text(given, name) {
        None | Some("false" | "0") => Ok(false),
        Some("true" | "1") => Ok(true),
        Some(_) => Err(CreateFault::Rule(Refusal::FlagForm)),
    }
}

/// Creates a release-asset record: the digest is `sha256:` and 64 lowercase hex digits.
///
/// # Errors
/// `digest-form`, and every refusal of the host's `module_create`.
pub async fn create_asset(
    host: &ObjectHost,
    key: &ModuleKey,
    given: &[(String, String)],
    grant: &WriteGrant<'_>,
    now: i64,
) -> Result<Created, CreateFault> {
    if let Some(digest) = text(given, "digest") {
        Digest::parse(digest).map_err(CreateFault::Rule)?;
    }
    host.module_create("ReleaseAsset", key, given, grant, now)
        .await
        .map_err(CreateFault::Host)
}

/// Creates a pin record: the target is a commit OR a version, never both, never neither.
///
/// # Errors
/// `pin-target-missing`, `pin-target-both`, `commit-form`, `version-form`, and every refusal of the host's `module_create`.
pub async fn create_pin(
    host: &ObjectHost,
    key: &ModuleKey,
    given: &[(String, String)],
    grant: &WriteGrant<'_>,
    now: i64,
) -> Result<Created, CreateFault> {
    PinTarget::from_fields(text(given, "commit-id"), text(given, "version"))
        .map_err(CreateFault::Rule)?;
    host.module_create("Pin", key, given, grant, now)
        .await
        .map_err(CreateFault::Host)
}

/// Creates a crate-owner record: a pinned owner names its repository.
///
/// # Errors
/// `owner-needs-repository`, `flag-form` (the flag is none of `true`, `1`, `false`, `0`), and every refusal of the host's `module_create`.
pub async fn create_crate_owner(
    host: &ObjectHost,
    key: &ModuleKey,
    given: &[(String, String)],
    grant: &WriteGrant<'_>,
    now: i64,
) -> Result<Created, CreateFault> {
    let pinned = flag(given, "pinned")?;
    let repository = text(given, "repository").filter(|id| !id.is_empty());
    check_owner(pinned, repository).map_err(CreateFault::Rule)?;
    host.module_create("CrateOwner", key, given, grant, now)
        .await
        .map_err(CreateFault::Host)
}

async fn owned_crate_sources(
    host: &ObjectHost,
    key: &ModuleKey,
    grant: &WriteGrant<'_>,
) -> Result<Vec<RecordRow>, CreateFault> {
    let mut rows = Vec::new();
    let mut after = None;
    loop {
        let page = host
            .module_list_owned("CrateSource", key, grant.call(), None, after.as_ref(), PAGE)
            .await
            .map_err(CreateFault::Host)?;
        rows.extend(page.records);
        match page.next {
            Some(cursor) => after = Some(cursor),
            None => return Ok(rows),
        }
    }
}

/// Creates a crate-source record: the ONE repository that may release the crate. `-`, `_` and letter case make no different name.
///
/// # Errors
/// `crate-source-taken` (a source of the principal already names the crate), the host's refusal of a row without its crate, and every refusal of the host's `module_create`.
pub async fn create_crate_source(
    host: &ObjectHost,
    key: &ModuleKey,
    given: &[(String, String)],
    grant: &WriteGrant<'_>,
    now: i64,
) -> Result<Created, CreateFault> {
    let mut sources = CrateSources::new();
    for row in owned_crate_sources(host, key, grant).await? {
        let field = |name: &str| {
            row.values
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, v)| v.as_str())
        };
        if let (Some(name), Some(repository)) = (field("crate"), field("repository")) {
            sources.add(name, repository).map_err(CreateFault::Rule)?;
        }
    }
    if let Some(name) = text(given, "crate") {
        sources
            .add(name, text(given, "repository").unwrap_or_default())
            .map_err(CreateFault::Rule)?;
    }
    host.module_create("CrateSource", key, given, grant, now)
        .await
        .map_err(CreateFault::Host)
}
