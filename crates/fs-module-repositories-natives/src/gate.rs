//! The tag gate over the decisions module: a release may become `published` only when the decision for this exact tag commit is `Landable`.
//!
//! The facts (what is true of the head), the rows (verdicts of different advisors on this exact head, oldest first) and the rules and the class
//! table come from the decisions module's objects; this gate keeps no verdict and no class of its own: it asks `decide` for the scope `Tag` and
//! says yes only to `Outcome::Landable`; every other answer (missing rows, a refusal, an open must, a bad head) is a no.
//!
//! Pattern: Strategy (the [`TagGate`] of this module) over the Decision operator of the decisions module.

use std::collections::BTreeSet;

use fs_module_decision_review::{Ask, ClassTable, Classifier, Outcome, Row, Rule, Scope, decide};

use crate::TagGate;

/// What the decision for one tag needs.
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

impl TagGate for DecisionGate {
    fn may_publish(&self, _repository: &str, tag_commit: &str) -> bool {
        let ask = Ask {
            head: tag_commit,
            scope: Scope::Tag,
            facts: &self.facts,
            classifier: self.classifier,
            open_musts: self.open_musts,
        };
        decide(&self.table, &self.rules, &ask, &self.rows).outcome == Outcome::Landable
    }
}
