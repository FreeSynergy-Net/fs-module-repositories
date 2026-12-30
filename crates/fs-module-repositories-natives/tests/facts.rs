//! Tests: the facts of a head are names, only the observed ones, never a class or a verdict.
//!
//! Pattern: Value object rows.

use fs_module_repositories_natives::{Observed, facts_of};

#[test]
fn only_what_holds_is_a_fact() {
    assert!(facts_of(Observed::default()).is_empty());
    let facts = facts_of(Observed {
        security_listed: true,
        code: true,
        ..Observed::default()
    });
    assert_eq!(
        facts.iter().map(String::as_str).collect::<Vec<_>>(),
        ["code", "security-list"]
    );
}

#[test]
fn every_flag_has_its_own_name() {
    let all = facts_of(Observed {
        security_listed: true,
        frozen: true,
        only_docs: true,
        only_checklist: true,
        only_format: true,
        only_pins: true,
        code: true,
        loosens_test: true,
        touches_gate: true,
    });
    assert_eq!(all.len(), 9);
}
