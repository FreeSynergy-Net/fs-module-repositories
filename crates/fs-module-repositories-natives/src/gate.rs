//! The decision gate: the ONE gate of the module, bound to one commit. A release may become `published` only when the decision for this exact
//! tag commit is `Landable`.
//!
//! The class table, the rules and the switch are fixed inside the module (the seeds of the decisions module today, its objects later): a caller
//! hands in only the verdict rows of the ASKED repository and what is observed about the head, never a table, rules or a switch. The gate keeps no
//! verdict and no class of its own: it asks `decide` and says yes only to `Outcome::Landable`; every other answer (missing rows, a refusal, an
//! open must, a bad head) is a no. A gate answers for its own commit only.
//!
//! Known limit (card in CHECKLIST.md, before a real tag): the open musts are fixed at 0 and the switch at `NotYet` inside the gate, so it never
//! sees an open condition of kind must; it must read them from the decisions module before the first real tag.
//!
//! Pattern: Facade over the Decision operator of the decisions module (the one gate of this module; no caller passes another).

use std::collections::BTreeSet;

use fs_module_decision_review::{
    Ask, ClassTable, Classifier, Outcome, Row, Rule, Scope, decide, fact, seed_rules, seeds,
};
use fs_module_repositories_rules::{Refusal, check_commit};

use crate::{CreateFault, Observed, facts_of};

/// The decision for one exact commit.
pub struct DecisionGate {
    head: String,
    table: ClassTable,
    rules: Vec<Rule>,
    rows: Vec<Row>,
    facts: BTreeSet<String>,
}

impl DecisionGate {
    /// A gate for `head` (40 or 64 lower-case hex) with the verdict `rows` of the asked repository (any row of another head is ignored by the
    /// decision) and what is `observed` about the head.
    ///
    /// # Errors
    /// `commit-form` when the head or the head of a row is not a commit id: nothing is decided on a malformed head.
    pub fn new(head: &str, rows: Vec<Row>, observed: Observed) -> Result<Self, CreateFault> {
        check_commit(head).map_err(CreateFault::Rule)?;
        if rows.iter().any(|row| check_commit(&row.head).is_err()) {
            return Err(CreateFault::Rule(Refusal::CommitForm));
        }
        Ok(Self {
            head: head.to_owned(),
            table: seeds(),
            rules: seed_rules(),
            rows,
            facts: facts_of(observed),
        })
    }

    fn outcome(&self, scope: Scope) -> Outcome {
        let mut facts = self.facts.clone();
        if scope == Scope::Tag {
            facts.insert(fact::TAG_ASKED.to_owned());
        }
        let ask = Ask {
            head: &self.head,
            scope,
            facts: &facts,
            classifier: Classifier::NotYet,
            open_musts: 0,
        };
        decide(&self.table, &self.rules, &ask, &self.rows).outcome
    }

    /// Whether the release at `tag_commit` may become `published`: yes only for the commit this gate is bound to.
    #[must_use]
    pub fn may_publish(&self, tag_commit: &str) -> bool {
        tag_commit == self.head && self.outcome(Scope::Tag) == Outcome::Landable
    }

    /// The land word: whether `head` may land: yes only for the commit this gate is bound to. The answer is a fact for the caller; nothing is
    /// written here.
    #[must_use]
    pub fn may_land(&self, head: &str) -> bool {
        head == self.head && self.outcome(Scope::Land) == Outcome::Landable
    }
}
