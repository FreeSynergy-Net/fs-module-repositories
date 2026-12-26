//! Rows of the file form of kind entries: what a signed package carries, and every refusal.
//!
//! Pattern: Table of rows - one line per case, the code of the refusal where it refuses.

use fs_module_repository_kinds::{
    AddressType, EntryRefused, FileRefused, KindEntry, KindRefused, KindRegistry, MAX_BYTES,
    MAX_KINDS, Provenance, Refresh, Scheme, parse_entries,
};

fn code(text: &str) -> &'static str {
    parse_entries(text).err().map_or("parsed", |e| e.code())
}

const HOLIDAYS: &str = r#"
[[kind]]
name = "holiday-list"
address-types = ["internet-address"]
format = "holiday-list"
refresh = 604800
signature-required = false

[[kind]]
name = "fetch-source"
address-types = ["internet-address"]
format = "wikidata-items"
signature-required = false
"#;

#[test]
fn a_file_of_entries_becomes_entries_with_the_defaults_of_the_narrow_entry() {
    let entries = parse_entries(HOLIDAYS).expect("file");
    assert_eq!(
        entries.iter().map(KindEntry::name).collect::<Vec<_>>(),
        ["holiday-list", "fetch-source"]
    );
    let first = &entries[0];
    assert!(first.allows(AddressType::InternetAddress) && !first.allows(AddressType::LocalPath));
    assert!(first.allows_scheme(Scheme::Https) && !first.allows_scheme(Scheme::Ssh));
    assert_eq!(first.format(), Some("holiday-list"));
    assert_eq!(first.refresh(), Refresh::Every(604_800));
    assert!(!first.tree() && !first.trust().writable && !first.trust().local_server_allowed);
    assert!(!first.trust().signature_required && first.widens_trust());
    assert_eq!(entries[1].refresh(), Refresh::Manual);
}

#[test]
fn every_key_and_word_is_read_and_an_empty_file_has_no_entries() {
    let all = r#"
[[kind]]
name = "git.local"
address-types = ["local-path", "internet-address"]
schemes = ["https", "ssh"]
format = "git"
tree = true
refresh = "manual"
writable = true
local-server-allowed = true
signature-required = true
"#;
    let entry = parse_entries(all).expect("file").remove(0);
    assert!(entry.allows(AddressType::LocalPath) && entry.allows_scheme(Scheme::Ssh));
    assert!(
        entry.tree()
            && entry.trust().writable
            && entry.trust().local_server_allowed
            && entry.trust().signature_required
    );
    assert_eq!(parse_entries("").expect("empty"), []);
}

#[test]
fn the_whole_file_is_refused_at_the_first_problem() {
    assert_eq!(code("[[kind]\nname"), "kind-file-syntax");
    assert_eq!(
        code("[[kind]]\nname = \"x\"\naddress-types = [\"internet-address\"]\ncolour = \"red\"\n"),
        "kind-file-syntax"
    );
    assert_eq!(code("[[kind]]\nname = \"x\"\n"), "kind-file-syntax");
    assert_eq!(
        code("[[kind]]\nname = \"x\"\naddress-types = [\"cloud\"]\n"),
        "kind-file-address-type"
    );
    assert_eq!(
        code(
            "[[kind]]\nname = \"x\"\naddress-types = [\"internet-address\"]\nschemes = [\"http\"]\n"
        ),
        "kind-file-scheme"
    );
    assert_eq!(
        code(
            "[[kind]]\nname = \"x\"\naddress-types = [\"internet-address\"]\nrefresh = \"daily\"\n"
        ),
        "kind-file-refresh"
    );
    assert_eq!(
        code("[[kind]]\nname = \"x\"\naddress-types = [\"internet-address\"]\nrefresh = 59\n"),
        "kind-file-entry"
    );
    assert_eq!(
        code("[[kind]]\nname = \"X\"\naddress-types = [\"internet-address\"]\n"),
        "kind-file-entry"
    );
    assert_eq!(
        code("[[kind]]\nname = \"x\"\naddress-types = []\n"),
        "kind-file-entry"
    );
    assert_eq!(
        code("[[kind]]\nname = \"x\"\naddress-types = [\"internet-address\"]\nschemes = []\n"),
        "kind-file-entry"
    );
    assert_eq!(
        code(
            "[[kind]]\nname = \"x\"\naddress-types = [\"internet-address\"]\nformat = \"Bad Name\"\n"
        ),
        "kind-file-entry"
    );
    assert_eq!(
        code(&format!("{HOLIDAYS}{HOLIDAYS}")),
        "kind-file-duplicate"
    );
    assert_eq!(
        parse_entries(&format!("{HOLIDAYS}{HOLIDAYS}")),
        Err(FileRefused::Duplicate(2))
    );
    // the place of a broken entry is given, never its text
    assert_eq!(
        parse_entries(&format!(
            "{HOLIDAYS}\n[[kind]]\nname = \"X Y\"\naddress-types = [\"internet-address\"]\n"
        )),
        Err(FileRefused::Entry(2, EntryRefused::Name))
    );
    // a good entry before a bad one does not get through: nothing is returned
    let mixed =
        format!("{HOLIDAYS}\n[[kind]]\nname = \"BAD\"\naddress-types = [\"internet-address\"]\n");
    assert!(parse_entries(&mixed).is_err());
}

#[test]
fn entries_of_a_file_widen_trust_only_for_a_trusted_contributor() {
    let entries = parse_entries(HOLIDAYS).expect("file");
    let mut stranger = KindRegistry::new();
    assert!(
        stranger
            .contribute(entries[0].clone(), Provenance::Other)
            .is_err()
    );
    let mut ours = KindRegistry::new();
    for entry in entries {
        assert_eq!(ours.contribute(entry, Provenance::Ours), Ok(()));
    }
    assert_eq!(
        ours.names().collect::<Vec<_>>(),
        ["fetch-source", "general", "holiday-list"]
    );
}

#[test]
fn a_file_over_the_bounds_is_refused_before_it_is_parsed() {
    assert_eq!(code(&" ".repeat(MAX_BYTES + 1)), "kind-file-too-large");
    let one = "[[kind]]\nname = \"a\"\naddress-types = [\"internet-address\"]\n";
    assert_eq!(code(&one.repeat(MAX_KINDS + 1)), "kind-file-too-large");
    // the inline form cannot get around the bound on the table count
    let one_inline =
        |n: usize| format!("{{ name = \"k{n}\", address-types = [\"internet-address\"] }},");
    let inline = (0..=MAX_KINDS).map(one_inline).collect::<Vec<_>>().concat();
    assert_eq!(code(&format!("kind = [{inline}]")), "kind-file-too-large");
    assert!(parse_entries(HOLIDAYS).is_ok());
}

#[test]
fn contribute_all_registers_every_entry_or_none() {
    let entries = parse_entries(HOLIDAYS).expect("file");
    let narrow =
        KindEntry::new("narrow", &[AddressType::InternetAddress], Some("x")).expect("entry");
    // the second entry widens trust and the contributor may not: the first (narrow) one is not left behind
    let mut kinds = KindRegistry::new();
    let mixed = vec![narrow.clone(), entries[0].clone()];
    assert_eq!(
        kinds.contribute_all(mixed, Provenance::Other),
        Err(KindRefused::WidensTrust("holiday-list".into()))
    );
    assert_eq!(kinds.names().collect::<Vec<_>>(), ["general"]);
    // a taken name as the second entry leaves nothing either; so does a name twice in the list
    let mut kinds = KindRegistry::new();
    kinds
        .contribute(entries[0].clone(), Provenance::Ours)
        .expect("first");
    let clash = vec![narrow.clone(), entries[0].clone()];
    assert_eq!(
        kinds.contribute_all(clash, Provenance::Ours),
        Err(KindRefused::Taken("holiday-list".into()))
    );
    assert!(kinds.get("narrow").is_none());
    let twice = vec![narrow.clone(), narrow.clone()];
    assert_eq!(
        kinds.contribute_all(twice, Provenance::Ours),
        Err(KindRefused::Taken("narrow".into()))
    );
    assert!(kinds.get("narrow").is_none());
    // and all of them go in when every rule holds
    assert_eq!(
        kinds.contribute_all(vec![narrow, entries[1].clone()], Provenance::Ours),
        Ok(())
    );
    assert_eq!(
        kinds.names().collect::<Vec<_>>(),
        ["fetch-source", "general", "holiday-list", "narrow"]
    );
}
