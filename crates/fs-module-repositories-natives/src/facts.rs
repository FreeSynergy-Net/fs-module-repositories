//! The facts of a head, as the names the review rules of the decisions module ask for.
//!
//! This module hands in FACTS (what is true of the head) and never a class or a verdict: the decisions module decides. Every fact has ONE
//! source: the guard kinds say whether the repository is on the security list or frozen, the git side says which files changed, the release
//! and pin records say whether a tag is asked and whether the repository is new.
//!
//! Pattern: Value object (a closed set of fact names built from plain observations).

use std::collections::BTreeSet;

/// The fact: the repository is on the security list (a guard kind says so).
pub const SECURITY_LISTED: &str = "security-list";
/// The fact: the repository is frozen (a guard kind says so).
pub const FROZEN: &str = "frozen";
/// The fact: the head changes checklist files only (the git side says so).
pub const ONLY_CHECKLIST: &str = "only-checklist";
/// The fact: a tag is asked at this head (a release record in the state `signed` names it).
pub const TAG_ASKED: &str = "tag-asked";
/// The fact: the repository has no release yet.
pub const NEW_REPOSITORY: &str = "new-repository";

/// What is observed about a head. Each flag is read from its one source by the caller of this module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Observed {
    /// A guard kind lists the repository as a security repository.
    pub security_listed: bool,
    /// A guard kind lists the repository as frozen.
    pub frozen: bool,
    /// The head changes checklist files only.
    pub only_checklist: bool,
    /// A release record at this tag commit is in the state `signed`.
    pub tag_asked: bool,
    /// The repository has no release record yet.
    pub new_repository: bool,
}

/// The fact names that hold for `observed`, in the form the decision operator reads.
#[must_use]
pub fn facts_of(observed: Observed) -> BTreeSet<String> {
    [
        (observed.security_listed, SECURITY_LISTED),
        (observed.frozen, FROZEN),
        (observed.only_checklist, ONLY_CHECKLIST),
        (observed.tag_asked, TAG_ASKED),
        (observed.new_repository, NEW_REPOSITORY),
    ]
    .into_iter()
    .filter_map(|(holds, name)| holds.then(|| name.to_owned()))
    .collect()
}
