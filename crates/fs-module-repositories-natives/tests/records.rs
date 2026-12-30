//! Tests: the words `pin.create`, `crate-owner.create` and `crate-source.create` over the host rig: the rules refuse before the host
//! sees the row, and a crate has one source.
//!
//! Pattern: Rig rows - the real host over the real sheet.

use std::path::{Path, PathBuf};

use fs_connection_local_contract::Acting;
use fs_core_objects_kit::{Rig, call, me};
use fs_module_repositories_natives::{
    create_asset, create_crate_owner, create_crate_source, create_pin,
};

const NOW: i64 = 1_794_823_200_000;
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(name)
}

fn pair(name: &str, value: &str) -> (String, String) {
    (name.to_owned(), value.to_owned())
}

async fn rig_with_repository() -> (Rig, String) {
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
            &[pair("title", "fs-module-repositories")],
            &owner.write().expect("writes open"),
            NOW,
        )
        .await
        .expect("the stand-in repository is created")
        .id
        .to_string();
    (rig, repository)
}

#[tokio::test]
async fn a_pin_names_a_commit_or_a_version_never_both_never_none() {
    let (rig, repo) = rig_with_repository().await;
    let seat = call(3, Acting::Machine, None, true);
    let grant = seat.write().expect("writes open");
    let base = vec![
        pair("holder", &repo),
        pair("place", "Cargo.toml"),
        pair("pin-kind", "crate"),
        pair("target", &repo),
    ];
    let none = create_pin(&rig.host, &rig.key, &base, &grant, NOW).await;
    assert_eq!(none.unwrap_err().code(), "pin-target-missing");
    let mut both = base.clone();
    both.extend([pair("commit-id", COMMIT), pair("version", "1.0.0")]);
    let refused = create_pin(&rig.host, &rig.key, &both, &grant, NOW).await;
    assert_eq!(refused.unwrap_err().code(), "pin-target-both");
    let mut commit = base.clone();
    commit.push(pair("commit-id", COMMIT));
    let made = create_pin(&rig.host, &rig.key, &commit, &grant, NOW).await;
    assert!(made.is_ok(), "{:?}", made.err().map(|e| e.code()));
}

#[tokio::test]
async fn a_pinned_owner_names_its_repository() {
    let (rig, repo) = rig_with_repository().await;
    let seat = call(3, Acting::Machine, None, true);
    let grant = seat.write().expect("writes open");
    let bare = vec![pair("crate", "fs-core-value"), pair("pinned", "true")];
    let refused = create_crate_owner(&rig.host, &rig.key, &bare, &grant, NOW).await;
    assert_eq!(refused.unwrap_err().code(), "owner-needs-repository");
    let one = vec![pair("crate", "fs-core-value"), pair("pinned", "1")];
    let refused = create_crate_owner(&rig.host, &rig.key, &one, &grant, NOW).await;
    assert_eq!(refused.unwrap_err().code(), "owner-needs-repository");
    let odd = vec![pair("crate", "fs-core-value"), pair("pinned", "yes")];
    let refused = create_crate_owner(&rig.host, &rig.key, &odd, &grant, NOW).await;
    assert_eq!(refused.unwrap_err().code(), "flag-form");
    let named = vec![
        pair("crate", "fs-core-value"),
        pair("pinned", "true"),
        pair("repository", &repo),
    ];
    let made = create_crate_owner(&rig.host, &rig.key, &named, &grant, NOW).await;
    assert!(made.is_ok(), "{:?}", made.err().map(|e| e.code()));
}

#[tokio::test]
async fn a_crate_has_one_source_whatever_its_spelling() {
    let (rig, repo) = rig_with_repository().await;
    let seat = call(3, Acting::Machine, None, true);
    let grant = seat.write().expect("writes open");
    let first = vec![pair("crate", "fs-core-value"), pair("repository", &repo)];
    let made = create_crate_source(&rig.host, &rig.key, &first, &grant, NOW).await;
    assert!(made.is_ok(), "{:?}", made.err().map(|e| e.code()));
    let second = vec![pair("crate", "FS_CORE_VALUE"), pair("repository", &repo)];
    let taken = create_crate_source(&rig.host, &rig.key, &second, &grant, NOW + 1).await;
    assert_eq!(taken.unwrap_err().code(), "crate-source-taken");
}

#[tokio::test]
async fn an_asset_digest_has_one_form() {
    let (rig, repo) = rig_with_repository().await;
    let seat = call(3, Acting::Machine, None, true);
    let grant = seat.write().expect("writes open");
    let media = rig
        .host
        .create(
            "MediaType",
            &[pair("title", "application/gzip")],
            &me(8).write().expect("writes open"),
            NOW,
        )
        .await
        .expect("the stand-in media type is created")
        .id
        .to_string();
    let bad = vec![
        pair("release", &repo),
        pair("name", "tool.tar.gz"),
        pair("media-type", &media),
        pair("size", "10"),
        pair("digest", "md5:abc"),
    ];
    let refused = create_asset(&rig.host, &rig.key, &bad, &grant, NOW).await;
    assert_eq!(refused.unwrap_err().code(), "digest-form");
}
