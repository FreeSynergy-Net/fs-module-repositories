//! Rows of the registry of kinds: the general entry, contribution, the trust rule and the admission of an address.
//!
//! Pattern: Table of rows - one line per case, the code of the refusal where it refuses.

use fs_module_repository_kinds::{
    AddressType, AdmitRefused, EntryRefused, GENERAL, KindEntry, KindRefused, KindRegistry,
    Provenance, Refresh, Scheme, Trust,
};

fn git() -> KindEntry {
    KindEntry::new("git", &[AddressType::InternetAddress], Some("git-tree")).expect("entry")
}

fn code(answer: Result<fs_module_repository_kinds::Address, AdmitRefused>) -> &'static str {
    answer.err().map_or("admitted", AdmitRefused::code)
}

#[test]
fn the_general_entry_is_always_there_takes_https_only_and_cannot_be_replaced() {
    let mut kinds = KindRegistry::new();
    let general = kinds.get(GENERAL).expect("general");
    assert!(
        !general.allows(AddressType::LocalPath) && general.allows(AddressType::InternetAddress)
    );
    assert!(general.allows_scheme(Scheme::Https) && !general.allows_scheme(Scheme::Ssh));
    assert_eq!(general.format(), None);
    assert!(!general.widens_trust());
    let again = KindEntry::new(GENERAL, &[AddressType::LocalPath], None).expect("entry");
    assert_eq!(
        kinds.contribute(again, Provenance::Ours),
        Err(KindRefused::Taken(GENERAL.into()))
    );
    assert_eq!(kinds.names().collect::<Vec<_>>(), [GENERAL]);
}

#[test]
fn a_domain_may_add_a_narrow_entry_but_never_shadow_one() {
    let mut kinds = KindRegistry::new();
    assert_eq!(kinds.contribute(git(), Provenance::Other), Ok(()));
    assert_eq!(kinds.names().collect::<Vec<_>>(), ["general", "git"]);
    assert_eq!(
        kinds.get("git").and_then(KindEntry::format),
        Some("git-tree")
    );
    assert_eq!(
        kinds.contribute(git(), Provenance::Ours),
        Err(KindRefused::Taken("git".into()))
    );
}

#[test]
fn an_entry_that_widens_trust_comes_only_from_a_trusted_contributor() {
    let local_server = git();
    let local_server = local_server.with_trust(Trust {
        local_server_allowed: true,
        ..Trust::NARROW
    });
    let writable = KindEntry::new("webdav", &AddressType::ALL, Some("webdav")).expect("entry");
    let writable = writable.with_trust(Trust {
        writable: true,
        ..Trust::NARROW
    });
    let unsigned = KindEntry::new("feed", &AddressType::ALL, Some("feed")).expect("entry");
    let unsigned = unsigned.with_trust(Trust {
        signature_required: false,
        ..Trust::NARROW
    });
    for (entry, name) in [
        (local_server, "git"),
        (writable, "webdav"),
        (unsigned, "feed"),
    ] {
        assert!(entry.widens_trust(), "{name}");
        let mut kinds = KindRegistry::new();
        let refused = kinds.contribute(entry.clone(), Provenance::Other);
        assert_eq!(refused, Err(KindRefused::WidensTrust(name.into())));
        assert_eq!(refused.expect_err("refused").code(), "kind-widens-trust");
        assert!(kinds.get(name).is_none(), "nothing changed");
        assert_eq!(
            kinds.contribute(entry.clone(), Provenance::Accepted),
            Ok(())
        );
        let mut ours = KindRegistry::new();
        assert_eq!(ours.contribute(entry, Provenance::Ours), Ok(()));
    }
}

#[test]
fn an_entry_is_checked_when_it_is_built() {
    assert_eq!(
        KindEntry::new("Git", &AddressType::ALL, None),
        Err(EntryRefused::Name)
    );
    assert_eq!(
        KindEntry::new("", &AddressType::ALL, None),
        Err(EntryRefused::Name)
    );
    assert_eq!(
        KindEntry::new("git", &[], None),
        Err(EntryRefused::NoAddressType)
    );
    assert_eq!(
        KindEntry::new("git", &AddressType::ALL, Some("Bad Format")),
        Err(EntryRefused::Format)
    );
    assert_eq!(
        git().with_refresh(Refresh::Every(59)),
        Err(EntryRefused::Refresh)
    );
    assert_eq!(
        git().with_refresh(Refresh::Every(60)).map(|e| e.refresh()),
        Ok(Refresh::Every(60))
    );
}

#[test]
fn an_address_is_admitted_by_the_type_of_the_kind_and_its_own_rule() {
    let mut kinds = KindRegistry::new();
    let folder = KindEntry::new("folder", &[AddressType::LocalPath], Some("tree")).expect("entry");
    kinds.contribute(folder, Provenance::Ours).expect("folder");
    assert_eq!(
        code(kinds.admit("folder", AddressType::LocalPath, "/srv/files")),
        "admitted"
    );
    assert_eq!(
        code(kinds.admit(
            "folder",
            AddressType::InternetAddress,
            "https://example.org"
        )),
        "kind-type-not-allowed"
    );
    assert_eq!(
        code(kinds.admit("folder", AddressType::LocalPath, "/srv/../etc")),
        "address-parent-segment"
    );
    assert_eq!(
        code(kinds.admit("nothing", AddressType::LocalPath, "/srv")),
        "kind-unknown"
    );
    assert_eq!(
        code(kinds.admit(
            GENERAL,
            AddressType::InternetAddress,
            "https://example.org/x"
        )),
        "admitted"
    );
}

#[test]
fn an_internet_address_at_a_local_place_needs_a_kind_that_allows_a_local_server() {
    let mut kinds = KindRegistry::new();
    let selfhosted = git();
    let selfhosted = selfhosted.with_trust(Trust {
        local_server_allowed: true,
        ..Trust::NARROW
    });
    kinds.contribute(selfhosted, Provenance::Ours).expect("git");
    for text in [
        "https://127.0.0.1/x",
        "https://localhost/x",
        "https://169.254.169.254/latest",
        "https://10.1.2.3/x",
        "https://[::1]/x",
    ] {
        assert_eq!(
            code(kinds.admit(GENERAL, AddressType::InternetAddress, text)),
            "address-local-place",
            "{text}"
        );
        assert_eq!(
            code(kinds.admit("git", AddressType::InternetAddress, text)),
            "admitted",
            "{text}"
        );
    }
    assert_eq!(
        code(kinds.admit(GENERAL, AddressType::InternetAddress, "https://example.org")),
        "admitted"
    );
}
