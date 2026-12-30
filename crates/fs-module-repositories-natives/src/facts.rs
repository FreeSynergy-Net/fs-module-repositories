//! The facts of a head, as the names the review rules of the decisions module ask for (`fs_module_decision_review::fact`, defined once there).
//!
//! This module hands in FACTS (what is true of the head) and never a class or a verdict: the decisions module decides. Every fact has ONE
//! source: the guard kinds say whether the repository is on the security list or frozen; the git side says which files changed and whether a
//! test is loosened or a gate touched. The fact `tag-asked` is not observed here: the gate adds it when it is asked about a tag.
//!
//! Pattern: Value object (a closed set of fact names built from plain observations).

use std::collections::BTreeSet;

use fs_module_decision_review::fact;

/// What is observed about a head. Each flag is read from its one source by the producer of this module (a card: today the caller fills it).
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
}

/// The fact names that hold for `observed`, in the form the decision operator reads.
#[must_use]
pub fn facts_of(observed: Observed) -> BTreeSet<String> {
    [
        (observed.only_docs, fact::ONLY_DOCS),
        (observed.only_checklist, fact::ONLY_CHECKLIST),
        (observed.only_format, fact::ONLY_FORMAT),
        (observed.only_pins, fact::ONLY_PINS),
        (observed.code, fact::CODE),
        (observed.security_listed, fact::SECURITY_LIST),
        (observed.frozen, fact::FROZEN),
        (observed.loosens_test, fact::LOOSENS_TEST),
        (observed.touches_gate, fact::TOUCHES_GATE),
    ]
    .into_iter()
    .filter(|(holds, _)| *holds)
    .map(|(_, name)| name.to_owned())
    .collect()
}
