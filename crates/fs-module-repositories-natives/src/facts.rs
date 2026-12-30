//! The facts of a head, as the names the review rules of the decisions module ask for.
//!
//! This module hands in FACTS (what is true of the head) and never a class or a verdict: the decisions module decides. Every fact has ONE
//! source: the guard kinds say whether the repository is on the security list or frozen; the git side says which files changed and whether a
//! test is loosened or a gate touched; the release records say whether a tag is asked.
//!
//! Pattern: Value object (a closed set of fact names built from plain observations).

use std::collections::BTreeSet;

/// The head changes documentation files only (the git side).
pub const ONLY_DOCS: &str = "only-docs";
/// The head changes checklist files only (the git side).
pub const ONLY_CHECKLIST: &str = "only-checklist";
/// The head changes format data files only (the git side).
pub const ONLY_FORMAT: &str = "only-format";
/// The head changes pin lines only (the git side).
pub const ONLY_PINS: &str = "only-pins";
/// The head changes code (the git side).
pub const CODE: &str = "code";
/// The repository is on the security list (a guard kind).
pub const SECURITY_LISTED: &str = "security-list";
/// The repository is frozen (a guard kind).
pub const FROZEN: &str = "frozen";
/// The head loosens a test (the git side).
pub const LOOSENS_TEST: &str = "loosens-test";
/// The head touches a gate (the git side).
pub const TOUCHES_GATE: &str = "touches-gate";
/// A tag is asked at this head (a release record in the state `signed` names it).
pub const TAG_ASKED: &str = "tag-asked";

/// What is observed about a head. Each flag is read from its one source by the caller of this module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct Observed {
    /// Documentation files only.
    pub only_docs: bool,
    /// Checklist files only.
    pub only_checklist: bool,
    /// Format data files only.
    pub only_format: bool,
    /// Pin lines only.
    pub only_pins: bool,
    /// Code changes.
    pub code: bool,
    /// The repository is on the security list.
    pub security_listed: bool,
    /// The repository is frozen.
    pub frozen: bool,
    /// A test is loosened.
    pub loosens_test: bool,
    /// A gate is touched.
    pub touches_gate: bool,
    /// A release record at this tag commit is in the state `signed`.
    pub tag_asked: bool,
}

/// The fact names that hold for `observed`, in the form the decision operator reads.
#[must_use]
pub fn facts_of(observed: Observed) -> BTreeSet<String> {
    [
        (observed.only_docs, ONLY_DOCS),
        (observed.only_checklist, ONLY_CHECKLIST),
        (observed.only_format, ONLY_FORMAT),
        (observed.only_pins, ONLY_PINS),
        (observed.code, CODE),
        (observed.security_listed, SECURITY_LISTED),
        (observed.frozen, FROZEN),
        (observed.loosens_test, LOOSENS_TEST),
        (observed.touches_gate, TOUCHES_GATE),
        (observed.tag_asked, TAG_ASKED),
    ]
    .into_iter()
    .filter(|(holds, _)| *holds)
    .map(|(_, name)| name.to_owned())
    .collect()
}
