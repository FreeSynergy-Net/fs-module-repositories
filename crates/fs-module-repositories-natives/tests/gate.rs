//! Tests: the decision gate is bound to one commit, its table, rules and switch are the module's own, and it says yes only to a landable
//! decision in the scope asked.
//!
//! Pattern: Facade rows.

use fs_module_decision_review::{Order, Row, RowScope, Verdict};
use fs_module_repositories_natives::{DecisionGate, Observed};

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const OTHER: &str = "89abcdef0123456789abcdef0123456789abcdef";

fn row(head: &str, advisor: &str, scope: RowScope, verdict: Verdict) -> Row {
    Row {
        head: head.to_owned(),
        scope,
        advisor: advisor.to_owned(),
        verdict,
        order: Order::Single,
    }
}

fn gate(rows: Vec<Row>, observed: Observed) -> DecisionGate {
    DecisionGate::new(COMMIT, rows, observed).expect("the head and the rows are commit ids")
}

#[test]
fn a_malformed_head_or_row_head_builds_no_gate() {
    let bad_head = DecisionGate::new("abc", Vec::new(), Observed::default());
    assert_eq!(bad_head.err().map(|e| e.code()), Some("commit-form"));
    let rows = vec![row("abc", "a1", RowScope::Tag, Verdict::Yes)];
    let bad_row = DecisionGate::new(COMMIT, rows, Observed::default());
    assert_eq!(bad_row.err().map(|e| e.code()), Some("commit-form"));
}

#[test]
fn no_row_opens_no_gate_whatever_is_observed() {
    for security_listed in [false, true] {
        for code in [false, true] {
            let observed = Observed {
                security_listed,
                code,
                ..Observed::default()
            };
            let gate = gate(Vec::new(), observed);
            assert!(!gate.may_publish(COMMIT));
            assert!(!gate.may_land(COMMIT));
        }
    }
}

#[test]
fn one_yes_row_of_the_scope_tag_publishes_a_normal_tag() {
    let rows = vec![row(COMMIT, "a1", RowScope::Tag, Verdict::Yes)];
    assert!(gate(rows, Observed::default()).may_publish(COMMIT));
}

#[test]
fn a_security_tag_needs_two_different_advisors() {
    let observed = Observed {
        security_listed: true,
        ..Observed::default()
    };
    let one = vec![row(COMMIT, "a3", RowScope::Tag, Verdict::Yes)];
    assert!(!gate(one, observed).may_publish(COMMIT));
    let same_twice = vec![
        row(COMMIT, "a3", RowScope::Tag, Verdict::Yes),
        row(COMMIT, "a3", RowScope::Tag, Verdict::Yes),
    ];
    assert!(!gate(same_twice, observed).may_publish(COMMIT));
    let two = vec![
        row(COMMIT, "a3", RowScope::Tag, Verdict::Yes),
        row(COMMIT, "a4", RowScope::Tag, Verdict::Yes),
    ];
    assert!(gate(two, observed).may_publish(COMMIT));
}

#[test]
fn a_row_of_the_other_scope_or_of_another_commit_does_not_count() {
    let land = vec![row(COMMIT, "a1", RowScope::Land, Verdict::Yes)];
    assert!(!gate(land, Observed::default()).may_publish(COMMIT));
    let other = vec![row(OTHER, "a1", RowScope::Tag, Verdict::Yes)];
    assert!(!gate(other, Observed::default()).may_publish(COMMIT));
}

#[test]
fn a_no_row_blocks() {
    let rows = vec![
        row(COMMIT, "a1", RowScope::Tag, Verdict::Yes),
        row(COMMIT, "a2", RowScope::Content, Verdict::No),
    ];
    assert!(!gate(rows, Observed::default()).may_publish(COMMIT));
}

#[test]
fn a_gate_answers_for_its_own_commit_only() {
    let rows = vec![
        row(COMMIT, "a1", RowScope::Tag, Verdict::Yes),
        row(OTHER, "a1", RowScope::Tag, Verdict::Yes),
    ];
    let gate = gate(rows, Observed::default());
    assert!(gate.may_publish(COMMIT));
    assert!(!gate.may_publish(OTHER));
}

#[test]
fn the_land_word_asks_the_scope_land_only() {
    let observed = Observed {
        code: true,
        ..Observed::default()
    };
    let land = vec![row(COMMIT, "a1", RowScope::Land, Verdict::Yes)];
    let landing = gate(land, observed);
    assert!(landing.may_land(COMMIT));
    assert!(!landing.may_land(OTHER));
    let tag_only = vec![row(COMMIT, "a1", RowScope::Tag, Verdict::Yes)];
    assert!(!gate(tag_only, observed).may_land(COMMIT));
}
