//! Tests: the word `release.advance` over the host rig: one state forward at a time, the state read back from the host, the tag gate asked
//! before `published`, a person's own hand and an AI refused.
//!
//! Pattern: Rig rows - the real host over the real sheet.

use std::path::{Path, PathBuf};

use fs_connection_local_contract::Acting;
use fs_core_objects_kit::{Rig, call, me};
use fs_module_decision_review::{Classifier, Order, Row, RowScope, Rule, Scope, Verdict, seeds};
use fs_module_repositories_natives::{
    DecisionGate, Observed, advance_release, create_release, facts_of,
};
use fs_module_repositories_rules::ReleaseState;

const NOW: i64 = 1_794_823_200_000;
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// The decision gate of a rig row: the release is tagged when the decisions module has a yes row of the scope tag on the commit.
fn gate(open: bool) -> DecisionGate {
    let rows = if open {
        vec![Row {
            head: COMMIT.to_owned(),
            scope: RowScope::Tag,
            advisor: "a1".to_owned(),
            verdict: Verdict::Yes,
            order: Order::Single,
        }]
    } else {
        Vec::new()
    };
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

fn dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(name)
}

async fn rig_with_draft() -> (Rig, fs_core_value::ObjectId) {
    let rig = Rig::open_with(
        &dir("../../sheet"),
        &[&dir("tests/base_standins")],
        1 << 20,
        NOW,
    )
    .await
    .expect("the host takes the kinds of the sheet");
    let owner = me(8);
    let repository = rig
        .host
        .create(
            "Repository",
            &[("title".to_owned(), "fs-module-repositories".to_owned())],
            &owner.write().expect("writes open"),
            NOW,
        )
        .await
        .expect("the stand-in repository is created")
        .id
        .to_string();
    let given = vec![
        ("version".to_owned(), "0.1.0".to_owned()),
        ("tag".to_owned(), "v0.1.0".to_owned()),
        ("tag-commit".to_owned(), COMMIT.to_owned()),
        ("repository".to_owned(), repository),
    ];
    let seat = call(3, Acting::Machine, None, true);
    let made = create_release(
        &rig.host,
        &rig.key,
        &given,
        &seat.write().expect("writes open"),
        NOW,
    )
    .await
    .expect("the draft is created");
    (rig, made.id)
}

#[tokio::test]
async fn a_release_moves_one_state_forward_at_a_time() {
    let (rig, id) = rig_with_draft().await;
    let seat = call(3, Acting::Machine, None, true);
    let grant = seat.write().expect("writes open");
    let open = gate(true);
    let skipped = advance_release(
        &rig.host,
        &rig.key,
        id,
        ReleaseState::Published,
        &open,
        &grant,
        NOW + 1,
    )
    .await;
    assert_eq!(skipped.unwrap_err().code(), "release-state-skipped");
    let signed = advance_release(
        &rig.host,
        &rig.key,
        id,
        ReleaseState::Signed,
        &open,
        &grant,
        NOW + 2,
    )
    .await;
    assert_eq!(signed.unwrap(), ReleaseState::Signed);
    let back = advance_release(
        &rig.host,
        &rig.key,
        id,
        ReleaseState::Draft,
        &open,
        &grant,
        NOW + 3,
    )
    .await;
    assert_eq!(back.unwrap_err().code(), "release-state-backward");
    let published = advance_release(
        &rig.host,
        &rig.key,
        id,
        ReleaseState::Published,
        &open,
        &grant,
        NOW + 4,
    )
    .await;
    assert_eq!(published.unwrap(), ReleaseState::Published);
    let yanked = advance_release(
        &rig.host,
        &rig.key,
        id,
        ReleaseState::Yanked,
        &open,
        &grant,
        NOW + 5,
    )
    .await;
    assert_eq!(yanked.unwrap(), ReleaseState::Yanked);
}

#[tokio::test]
async fn a_closed_gate_keeps_a_signed_release_from_being_published() {
    let (rig, id) = rig_with_draft().await;
    let seat = call(3, Acting::Machine, None, true);
    let grant = seat.write().expect("writes open");
    let closed = gate(false);
    advance_release(
        &rig.host,
        &rig.key,
        id,
        ReleaseState::Signed,
        &closed,
        &grant,
        NOW + 1,
    )
    .await
    .expect("signing does not ask the tag gate");
    let refused = advance_release(
        &rig.host,
        &rig.key,
        id,
        ReleaseState::Published,
        &closed,
        &grant,
        NOW + 2,
    )
    .await;
    assert_eq!(refused.unwrap_err().code(), "release-gate-closed");
    let again = advance_release(
        &rig.host,
        &rig.key,
        id,
        ReleaseState::Published,
        &gate(true),
        &grant,
        NOW + 3,
    )
    .await;
    assert_eq!(again.unwrap(), ReleaseState::Published);
}

#[tokio::test]
async fn a_persons_own_hand_and_an_ai_cannot_advance() {
    let (rig, id) = rig_with_draft().await;
    let own = me(8);
    let by_hand = advance_release(
        &rig.host,
        &rig.key,
        id,
        ReleaseState::Signed,
        &gate(true),
        &own.write().expect("writes open"),
        NOW + 1,
    )
    .await;
    assert_eq!(by_hand.unwrap_err().code(), "actor-not-a-person");
    let ai = call(2, Acting::Ai, None, true);
    let by_ai = advance_release(
        &rig.host,
        &rig.key,
        id,
        ReleaseState::Signed,
        &gate(true),
        &ai.write().expect("writes open"),
        NOW + 2,
    )
    .await;
    assert_eq!(by_ai.unwrap_err().code(), "actor-not-a-person");
}
