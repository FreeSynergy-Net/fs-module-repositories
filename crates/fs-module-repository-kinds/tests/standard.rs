//! Rows of the standard kind entries: each entry's address rule, its trust, and the refusal of a widening copy from a stranger.
//!
//! Pattern: Table of rows - one line per entry and case, the code of the refusal where it refuses.

use fs_module_repository_kinds::{
    Address, AddressType, AdmitRefused, GENERAL, KindRefused, KindRegistry, Provenance,
    standard_entries,
};

fn code(answer: Result<Address, AdmitRefused>) -> &'static str {
    answer.err().map_or("admitted", AdmitRefused::code)
}

#[test]
fn the_standard_entries_are_catalog_disk_and_git_in_name_order_next_to_the_general_one() {
    let names: Vec<_> = standard_entries()
        .iter()
        .map(|e| e.name().to_owned())
        .collect();
    assert_eq!(names, ["catalog", "disk", "git"]);
    let kinds = KindRegistry::with_standard().expect("registry");
    assert_eq!(
        kinds.names().collect::<Vec<_>>(),
        ["catalog", "disk", "general", "git"]
    );
}

#[test]
fn the_catalog_takes_an_https_address_only_and_widens_nothing() {
    let kinds = KindRegistry::with_standard().expect("registry");
    let catalog = kinds.get("catalog").expect("catalog");
    assert!(!catalog.widens_trust());
    assert!(!catalog.tree() && !catalog.trust().writable && catalog.trust().signature_required);
    assert_eq!(catalog.format(), Some("package-catalog"));
    assert_eq!(
        code(kinds.admit(
            "catalog",
            AddressType::InternetAddress,
            "https://repository.example.org/index"
        )),
        "admitted"
    );
    assert_eq!(
        code(kinds.admit(
            "catalog",
            AddressType::InternetAddress,
            "ssh://git@example.org/x"
        )),
        "kind-scheme-not-allowed"
    );
    assert_eq!(
        code(kinds.admit("catalog", AddressType::LocalPath, "/srv/mirror")),
        "kind-type-not-allowed"
    );
    assert_eq!(
        code(kinds.admit(
            "catalog",
            AddressType::InternetAddress,
            "https://127.0.0.1/x"
        )),
        "address-local-place"
    );
    assert_eq!(
        code(kinds.admit(
            "catalog",
            AddressType::InternetAddress,
            "https://10.0.0.1/x"
        )),
        "address-local-place"
    );
}

#[test]
fn the_disk_takes_a_local_path_only_and_is_a_written_tree() {
    let kinds = KindRegistry::with_standard().expect("registry");
    let disk = kinds.get("disk").expect("disk");
    assert!(disk.tree() && disk.trust().writable && disk.widens_trust());
    assert_eq!(disk.format(), Some("tree"));
    assert_eq!(
        code(kinds.admit("disk", AddressType::LocalPath, "/srv/files")),
        "admitted"
    );
    assert_eq!(
        code(kinds.admit("disk", AddressType::LocalPath, "/srv/../etc")),
        "address-parent-segment"
    );
    assert_eq!(
        code(kinds.admit("disk", AddressType::LocalPath, "files")),
        "address-not-absolute"
    );
    assert_eq!(
        code(kinds.admit(
            "disk",
            AddressType::InternetAddress,
            "https://example.org/x"
        )),
        "kind-type-not-allowed"
    );
}

#[test]
fn the_git_takes_a_local_path_https_or_ssh_and_never_a_local_server_address() {
    let kinds = KindRegistry::with_standard().expect("registry");
    let git = kinds.get("git").expect("git");
    assert!(
        git.tree()
            && git.trust().writable
            && git.widens_trust()
            && !git.trust().local_server_allowed
    );
    assert_eq!(
        code(kinds.admit("git", AddressType::LocalPath, "/srv/repos/x.git")),
        "admitted"
    );
    assert_eq!(
        code(kinds.admit(
            "git",
            AddressType::InternetAddress,
            "https://example.org/x.git"
        )),
        "admitted"
    );
    assert_eq!(
        code(kinds.admit(
            "git",
            AddressType::InternetAddress,
            "ssh://git@example.org/x.git"
        )),
        "admitted"
    );
    assert_eq!(
        code(kinds.admit(
            "git",
            AddressType::InternetAddress,
            "ssh://git@192.168.1.5/x.git"
        )),
        "address-local-place"
    );
    assert_eq!(
        code(kinds.admit(
            "git",
            AddressType::InternetAddress,
            "https://user:secret@example.org/x.git"
        )),
        "address-credentials"
    );
    assert_eq!(
        code(kinds.admit(
            "git",
            AddressType::InternetAddress,
            "http://example.org/x.git"
        )),
        "address-scheme"
    );
}

#[test]
fn a_stranger_cannot_add_a_copy_of_a_widening_entry_but_may_add_the_narrow_one() {
    for entry in standard_entries() {
        let mut kinds = KindRegistry::new();
        let wide = entry.widens_trust();
        let name = entry.name().to_owned();
        let answer = kinds.contribute(entry, Provenance::Other);
        if wide {
            assert_eq!(
                answer,
                Err(KindRefused::WidensTrust(name.clone())),
                "{name}"
            );
            assert!(kinds.get(&name).is_none(), "{name}: nothing changed");
        } else {
            assert_eq!(answer, Ok(()), "{name}");
        }
    }
    // the general name stays taken whoever asks
    let mut kinds = KindRegistry::with_standard().expect("registry");
    let general = standard_entries().remove(0);
    assert_ne!(general.name(), GENERAL);
    assert!(
        kinds.contribute(general, Provenance::Ours).is_err(),
        "a second catalog is the key taken"
    );
}
