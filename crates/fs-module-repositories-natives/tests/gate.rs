//! Tests: the decision gate says yes only to a landable decision for the exact tag commit, in scope Tag.
//!
//! Pattern: Strategy rows.

use fs_module_decision_review::{Classifier, Order, Row, RowScope, Rule, Scope, Verdict, seeds};
use fs_module_repositories_natives::{DecisionGate, Observed, facts_of};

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

fn gate(rows: Vec<Row>) -> DecisionGate {
    DecisionGate {
        table: seeds(),
        rules: vec![Rule {
            name: "tag".to_owned(),
            scope: Scope::Tag,
            when: "tag-asked".to_owned(),
            gives: "normal".to_owned(),
        }],
        rows,
        facts: facts_of(Observed {
            tag_asked: true,
            ..Observed::default()
        }),
        classifier: Classifier::InForce,
        open_musts: 0,
    }
}

#[test]
fn a_tag_without_a_row_is_not_published() {
    assert!(!gate(Vec::new()).may_publish(COMMIT));
}

#[test]
fn one_yes_row_of_the_scope_tag_on_the_exact_commit_publishes() {
    let rows = vec![row(COMMIT, "a1", RowScope::Tag, Verdict::Yes)];
    assert!(gate(rows).may_publish(COMMIT));
}

#[test]
fn a_row_of_the_scope_land_or_of_another_commit_does_not_count() {
    let land = vec![row(COMMIT, "a1", RowScope::Land, Verdict::Yes)];
    assert!(!gate(land).may_publish(COMMIT));
    let other = vec![row(OTHER, "a1", RowScope::Tag, Verdict::Yes)];
    assert!(!gate(other).may_publish(COMMIT));
}

#[test]
fn a_no_row_blocks_and_a_bad_commit_is_never_published() {
    let rows = vec![
        row(COMMIT, "a1", RowScope::Tag, Verdict::Yes),
        row(COMMIT, "a2", RowScope::Content, Verdict::No),
    ];
    assert!(!gate(rows).may_publish(COMMIT));
    let yes = vec![row("abc", "a1", RowScope::Tag, Verdict::Yes)];
    assert!(!gate(yes).may_publish("abc"));
}

#[test]
fn the_land_word_asks_the_scope_land_only() {
    let mut land = gate(vec![row(COMMIT, "a1", RowScope::Land, Verdict::Yes)]);
    land.rules.push(Rule {
        name: "land".to_owned(),
        scope: Scope::Land,
        when: "tag-asked".to_owned(),
        gives: "normal".to_owned(),
    });
    assert!(land.may_land(COMMIT));
    assert!(!land.may_publish(COMMIT));
    let tag_only = gate(vec![row(COMMIT, "a1", RowScope::Tag, Verdict::Yes)]);
    assert!(!tag_only.may_land(COMMIT));
}
