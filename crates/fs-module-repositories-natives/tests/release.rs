//! Tests: the word `release.create` over the host rig (the real host over the real sheet, an in-memory store): a machine seat creates a
//! draft for its principal; the rules refuse a bad row before the host sees it; a person's own hand and an AI are refused by the host.
//!
//! Pattern: Rig rows - the real host over the real sheet.

use std::path::{Path, PathBuf};

use fs_connection_local_contract::Acting;
use fs_core_objects_kit::{Rig, call, me};
use fs_module_repositories_natives::create_release;

const NOW: i64 = 1_794_823_200_000;
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn sheet_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sheet")
}

fn standins_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/base_standins")
}

fn row(
    repository: &str,
    version: &str,
    commit: &str,
    state: Option<&str>,
) -> Vec<(String, String)> {
    let mut given = vec![
        ("version".to_owned(), version.to_owned()),
        ("tag".to_owned(), format!("v{version}")),
        ("tag-commit".to_owned(), commit.to_owned()),
        ("repository".to_owned(), repository.to_owned()),
    ];
    if let Some(state) = state {
        given.push(("state".to_owned(), state.to_owned()));
    }
    given
}

/// A stand-in repository record owned by person 8, the principal of the machine seats of the kit; its id as the text of a reference.
async fn repository(rig: &Rig) -> String {
    let owner = me(8);
    rig.host
        .create(
            "Repository",
            &[("title".to_owned(), "fs-module-repositories".to_owned())],
            &owner.write().expect("writes open"),
            NOW,
        )
        .await
        .expect("the stand-in repository is created")
        .id
        .to_string()
}

async fn rig() -> Rig {
    Rig::open_with(&sheet_dir(), &[&standins_dir()], 1 << 20, NOW)
        .await
        .expect("the host takes the kinds of the sheet")
}

#[tokio::test]
async fn a_machine_seat_creates_a_draft_release() {
    let rig = rig().await;
    let repo = repository(&rig).await;
    let seat = call(3, Acting::Machine, None, true);
    let made = create_release(
        &rig.host,
        &rig.key,
        &row(&repo, "0.1.0", COMMIT, None),
        &seat.write().expect("writes open"),
        NOW,
    )
    .await;
    assert!(made.is_ok(), "{:?}", made.err().map(|e| e.code()));
}

#[tokio::test]
async fn a_bad_version_or_commit_is_refused_by_the_rules() {
    let rig = rig().await;
    let repo = repository(&rig).await;
    let seat = call(3, Acting::Machine, None, true);
    let grant = seat.write().expect("writes open");
    let version = create_release(
        &rig.host,
        &rig.key,
        &row(&repo, "1.0", COMMIT, None),
        &grant,
        NOW,
    )
    .await;
    assert_eq!(version.unwrap_err().code(), "version-form");
    let commit = create_release(
        &rig.host,
        &rig.key,
        &row(&repo, "1.0.0", "abc", None),
        &grant,
        NOW,
    )
    .await;
    assert_eq!(commit.unwrap_err().code(), "commit-form");
    let mut wrong_tag = row(&repo, "1.0.0", COMMIT, None);
    wrong_tag.retain(|(name, _)| name != "tag");
    wrong_tag.push(("tag".to_owned(), "v1.0.1".to_owned()));
    let tag = create_release(&rig.host, &rig.key, &wrong_tag, &grant, NOW).await;
    assert_eq!(tag.unwrap_err().code(), "tag-form");
    let mut no_version = row(&repo, "1.0.0", COMMIT, None);
    no_version.retain(|(name, _)| name != "version");
    let bare = create_release(&rig.host, &rig.key, &no_version, &grant, NOW).await;
    assert_eq!(bare.unwrap_err().code(), "tag-form");
}

#[tokio::test]
async fn a_release_is_created_in_the_draft_state_only() {
    let rig = rig().await;
    let repo = repository(&rig).await;
    let seat = call(3, Acting::Machine, None, true);
    let grant = seat.write().expect("writes open");
    for state in ["signed", "published", "yanked"] {
        let made = create_release(
            &rig.host,
            &rig.key,
            &row(&repo, "1.0.0", COMMIT, Some(state)),
            &grant,
            NOW,
        )
        .await;
        assert_eq!(made.unwrap_err().code(), "release-state-skipped", "{state}");
    }
    let draft = create_release(
        &rig.host,
        &rig.key,
        &row(&repo, "1.0.0", COMMIT, Some("draft")),
        &grant,
        NOW,
    )
    .await;
    assert!(draft.is_ok());
}

#[tokio::test]
async fn a_persons_own_hand_and_an_ai_are_refused_by_the_host() {
    let rig = rig().await;
    let repo = repository(&rig).await;
    let own = me(1);
    let by_hand = create_release(
        &rig.host,
        &rig.key,
        &row(&repo, "2.0.0", COMMIT, None),
        &own.write().expect("writes open"),
        NOW,
    )
    .await;
    assert_eq!(by_hand.unwrap_err().code(), "actor-not-a-person");
    let ai = call(2, Acting::Ai, None, true);
    let by_ai = create_release(
        &rig.host,
        &rig.key,
        &row(&repo, "2.0.0", COMMIT, None),
        &ai.write().expect("writes open"),
        NOW,
    )
    .await;
    assert_eq!(by_ai.unwrap_err().code(), "actor-not-a-person");
}
