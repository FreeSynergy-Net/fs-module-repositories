//! The tag gate over the decisions module: a release may become `published` only when the decision for this exact tag commit is `Landable`.
//!
//! The facts (what is true of the head), the rows (verdicts of different advisors on this exact head, oldest first) and the rules and the class
//! table come from the decisions module's objects; this gate keeps no verdict and no class of its own: it asks `decide` for the scope `Tag` and
//! says yes only to `Outcome::Landable`; every other answer (missing rows, a refusal, an open must, a bad head) is a no.
//!
//! Pattern: Facade over the Decision operator of the decisions module (the one gate of this module; no caller passes another).

use std::collections::BTreeSet;

use fs_module_decision_review::{Ask, ClassTable, Classifier, Outcome, Row, Rule, Scope, decide};

/// What the decision for one tag needs.
///
/// Two rules for whoever fills it: the `rows` are only the rows of the ASKED repository (a malformed head in any row answers `BadHead` for the
/// whole decision), and the `facts` are computed by this module from the head's diff and the guard lists, never taken from the lander.
pub struct DecisionGate {
    /// The classes.
    pub table: ClassTable,
    /// The rules that give a class to a head.
    pub rules: Vec<Rule>,
    /// The verdict rows, oldest first.
    pub rows: Vec<Row>,
    /// The facts of the head (see [`crate::facts_of`]).
    pub facts: BTreeSet<String>,
    /// The switch `classifier-in-force`.
    pub classifier: Classifier,
    /// How many conditions of kind `must` are still open on the head.
    pub open_musts: u32,
}

impl DecisionGate {
    /// What the decision says for `head` in `scope` (Land: may the head land; Tag: may the release be published).
    #[must_use]
    pub fn outcome(&self, head: &str, scope: Scope) -> Outcome {
        let ask = Ask {
            head,
            scope,
            facts: &self.facts,
            classifier: self.classifier,
            open_musts: self.open_musts,
        };
        decide(&self.table, &self.rules, &ask, &self.rows).outcome
    }

    /// The land word: whether the exact head may land. The answer is a fact for the caller; nothing is written here.
    #[must_use]
    pub fn may_land(&self, head: &str) -> bool {
        self.outcome(head, Scope::Land) == Outcome::Landable
    }
}

impl DecisionGate {
    /// Whether the release at `tag_commit` may become `published`.
    #[must_use]
    pub fn may_publish(&self, tag_commit: &str) -> bool {
        self.outcome(tag_commit, Scope::Tag) == Outcome::Landable
    }
}
