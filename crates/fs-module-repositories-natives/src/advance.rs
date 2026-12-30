//! The word `release.advance`: a machine seat or a run moves a release one state forward (draft, signed, published, yanked).
//!
//! The word reads the state back from the host (a caller is never believed about the current state), lets the rules crate decide whether the
//! move is the very next one, and asks the tag gate before a release becomes `published` (that is the tag). The write goes through the
//! host's `module_update` under the revision that was read, so a record that moved meanwhile is refused (`changed`) and nothing is retried.
//!
//! Pattern: State (the rules' state line) + Strategy (the [`TagGate`] that answers "may this be tagged").

use fs_core_objects_host::{ModuleKey, ObjectHost};
use fs_core_value::ObjectId;
use fs_door_client::WriteGrant;
use fs_module_repositories_rules::{Refusal, ReleaseState};

use crate::CreateFault;

/// The kind of the release records in the sheet.
const KIND: &str = "Release";

/// The page size while the record is looked for.
const PAGE: usize = 200;

/// Answers whether the release of one repository at one commit may be published (tagged). The decision itself (rows, class, musts) belongs to
/// the decisions module; this module hands in the facts of the release and proceeds only on a yes.
pub trait TagGate {
    /// Whether the release of `repository` (the id text of its record) at `tag_commit` may become `published`.
    fn may_publish(&self, repository: &str, tag_commit: &str) -> bool;
}

/// Moves the release `id` to the state `next`; returns the state after the move.
///
/// # Errors
/// `release-state-backward` and `release-state-skipped` (not the very next state), `release-missing` (no such release of this principal),
/// `release-gate-closed` (the tag gate said no), and every refusal of the host (`changed`, `actor-not-a-person`, ...).
pub async fn advance_release(
    host: &ObjectHost,
    key: &ModuleKey,
    id: ObjectId,
    next: ReleaseState,
    gate: &dyn TagGate,
    grant: &WriteGrant<'_>,
    now: i64,
) -> Result<ReleaseState, CreateFault> {
    let mut after = None;
    let found = loop {
        let page = host
            .module_list_owned(KIND, key, grant.call(), None, after.as_ref(), PAGE)
            .await
            .map_err(CreateFault::Host)?;
        if let Some(row) = page.records.into_iter().find(|row| row.id == id) {
            break row;
        }
        match page.next {
            Some(cursor) => after = Some(cursor),
            None => return Err(CreateFault::Rule(Refusal::ReleaseMissing)),
        }
    };
    let value = |name: &str| {
        found
            .values
            .iter()
            .find(|(field, _)| field == name)
            .map_or("", |(_, text)| text.as_str())
            .to_owned()
    };
    let current = ReleaseState::from_word(&value("state"))
        .ok_or(CreateFault::Rule(Refusal::ReleaseMissing))?;
    let moved = current.advance(next).map_err(CreateFault::Rule)?;
    if moved == ReleaseState::Published
        && !gate.may_publish(&value("repository"), &value("tag-commit"))
    {
        return Err(CreateFault::Rule(Refusal::GateClosed));
    }
    host.module_update(
        KIND,
        id,
        key,
        found.revision,
        &[("state".to_owned(), moved.word().to_owned())],
        grant,
        now,
    )
    .await
    .map_err(CreateFault::Host)?;
    Ok(moved)
}
