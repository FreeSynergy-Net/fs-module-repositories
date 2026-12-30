use fs_module_repositories_rules::{
    CrateSources, Digest, PinTarget, Refusal, ReleaseState, check_owner,
};

const HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

#[test]
fn the_state_line_goes_forward_only() {
    assert_eq!(
        ReleaseState::Draft.advance(ReleaseState::Signed),
        Ok(ReleaseState::Signed)
    );
    assert_eq!(
        ReleaseState::Signed.advance(ReleaseState::Published),
        Ok(ReleaseState::Published)
    );
    assert_eq!(
        ReleaseState::Published.advance(ReleaseState::Yanked),
        Ok(ReleaseState::Yanked)
    );
    assert_eq!(
        ReleaseState::Draft.advance(ReleaseState::Published),
        Err(Refusal::StateSkipped)
    );
    assert_eq!(
        ReleaseState::Draft.advance(ReleaseState::Yanked),
        Err(Refusal::StateSkipped)
    );
    assert_eq!(
        ReleaseState::Signed.advance(ReleaseState::Yanked),
        Err(Refusal::StateSkipped)
    );
    assert_eq!(
        ReleaseState::Yanked.advance(ReleaseState::Yanked),
        Err(Refusal::StateBackward)
    );
    assert_eq!(
        ReleaseState::Published.advance(ReleaseState::Signed),
        Err(Refusal::StateBackward)
    );
    assert_eq!(
        ReleaseState::Yanked.advance(ReleaseState::Published),
        Err(Refusal::StateBackward)
    );
    assert_eq!(
        ReleaseState::Signed.advance(ReleaseState::Signed),
        Err(Refusal::StateBackward)
    );
}

#[test]
fn a_published_release_is_fixed() {
    assert_eq!(ReleaseState::Draft.may_edit_fields(), Ok(()));
    assert_eq!(ReleaseState::Signed.may_edit_fields(), Ok(()));
    assert_eq!(
        ReleaseState::Published.may_edit_fields(),
        Err(Refusal::ReleaseFixed)
    );
    assert_eq!(
        ReleaseState::Yanked.may_edit_fields(),
        Err(Refusal::ReleaseFixed)
    );
}

#[test]
fn state_words_round_trip() {
    for state in [
        ReleaseState::Draft,
        ReleaseState::Signed,
        ReleaseState::Published,
        ReleaseState::Yanked,
    ] {
        assert_eq!(ReleaseState::from_word(state.word()), Some(state));
    }
    assert_eq!(ReleaseState::from_word("deleted"), None);
}

#[test]
fn the_digest_has_one_form() {
    assert!(Digest::parse(&format!("sha256:{HEX}")).is_ok());
    for bad in [
        HEX.to_owned(),
        format!("sha256:{}", &HEX[1..]),
        format!("sha256:{}", HEX.to_uppercase()),
        format!("sha512:{HEX}"),
        String::new(),
    ] {
        assert_eq!(Digest::parse(&bad), Err(Refusal::DigestForm), "{bad}");
    }
}

#[test]
fn a_pin_names_a_commit_or_a_version() {
    let commit = &HEX[..40];
    assert_eq!(
        PinTarget::from_fields(Some(commit), None),
        Ok(PinTarget::Commit(commit.to_owned()))
    );
    assert_eq!(
        PinTarget::from_fields(None, Some("0.4.0")),
        Ok(PinTarget::Version("0.4.0".to_owned()))
    );
    assert_eq!(
        PinTarget::from_fields(Some(commit), Some("0.4.0")),
        Err(Refusal::PinTargetBoth)
    );
    assert_eq!(
        PinTarget::from_fields(None, None),
        Err(Refusal::PinTargetMissing)
    );
    assert_eq!(
        PinTarget::from_fields(Some(""), Some("")),
        Err(Refusal::PinTargetMissing)
    );
    assert_eq!(
        PinTarget::from_fields(Some("abc"), None),
        Err(Refusal::CommitForm)
    );
}

#[test]
fn a_pin_version_is_semantic() {
    for good in ["0.4.0", "1.2.3-rc.1", "1.2.3+build.5", "1.0.0-alpha-1+x.y"] {
        assert!(PinTarget::from_fields(None, Some(good)).is_ok(), "{good}");
    }
    for bad in [
        "1.2", "1.2.3.4", "01.2.3", "1.2.3-", "1.2.3-01", "1.2.3+", "v1.2.3", "1.2.x", "main",
    ] {
        assert_eq!(
            PinTarget::from_fields(None, Some(bad)),
            Err(Refusal::VersionForm),
            "{bad}"
        );
    }
}

#[test]
fn a_crate_name_is_one_name_by_cargo_rules() {
    let mut sources = CrateSources::new();
    assert_eq!(
        sources.add("fs_core-Value", "https://example.org/a"),
        Ok(())
    );
    assert_eq!(
        sources.add("FS-CORE-VALUE", "https://example.org/b"),
        Err(Refusal::CrateSourceTaken)
    );
    assert_eq!(
        sources.add("fs-core_value", "https://example.org/b"),
        Err(Refusal::CrateSourceTaken)
    );
    assert_eq!(
        sources.repository_of("fs-core-value"),
        Some("https://example.org/a")
    );
}

#[test]
fn a_crate_has_one_source() {
    let mut sources = CrateSources::new();
    assert_eq!(
        sources.add(
            "fs-core-value",
            "https://github.com/FreeSynergy-Net/fs-core-registry"
        ),
        Ok(())
    );
    assert_eq!(
        sources.add("fs-core-value", "https://github.com/FreeSynergy-Net/other"),
        Err(Refusal::CrateSourceTaken)
    );
    assert_eq!(
        sources.add(
            "fs-core-value",
            "https://github.com/FreeSynergy-Net/fs-core-registry"
        ),
        Err(Refusal::CrateSourceTaken)
    );
    assert_eq!(
        sources.repository_of("fs-core-value"),
        Some("https://github.com/FreeSynergy-Net/fs-core-registry")
    );
    assert_eq!(sources.repository_of("fs-other"), None);
}

#[test]
fn a_pinned_owner_names_its_repository() {
    assert_eq!(check_owner(true, None), Err(Refusal::OwnerNeedsRepository));
    assert_eq!(
        check_owner(true, Some("")),
        Err(Refusal::OwnerNeedsRepository)
    );
    assert_eq!(check_owner(true, Some("fs-core-registry")), Ok(()));
    assert_eq!(check_owner(false, None), Ok(()));
}

#[test]
fn refusal_codes_are_distinct() {
    let all = [
        Refusal::StateBackward,
        Refusal::StateSkipped,
        Refusal::VersionForm,
        Refusal::ReleaseFixed,
        Refusal::DigestForm,
        Refusal::PinTargetMissing,
        Refusal::PinTargetBoth,
        Refusal::CommitForm,
        Refusal::CrateSourceTaken,
        Refusal::OwnerNeedsRepository,
        Refusal::ReleaseMissing,
        Refusal::GateClosed,
        Refusal::FlagForm,
        Refusal::TagForm,
    ];
    let mut codes: Vec<_> = all.iter().map(|refusal| refusal.code()).collect();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), all.len());
}

#[test]
fn a_tag_is_lockstep_or_per_crate_and_names_the_version_of_the_release() {
    use fs_module_repositories_rules::check_tag;
    assert!(check_tag("v0.1.0", "0.1.0").is_ok());
    assert!(check_tag("fs-core-value-v0.4.0", "0.4.0").is_ok());
    for bad in [
        "0.1.0",
        "v0.1",
        "v01.0.0",
        "v0.1.0-rc1",
        "refs/tags/v0.1.0",
        "-v0.1.0",
        "Fs-v0.1.0",
        "x/y-v0.1.0",
        "a--v0.1.0",
        "a_-v0.1.0",
    ] {
        assert_eq!(
            check_tag(bad, "0.1.0").unwrap_err().code(),
            "tag-form",
            "{bad}"
        );
    }
    assert_eq!(check_tag("v0.1.1", "0.1.0").unwrap_err().code(), "tag-form");
}
