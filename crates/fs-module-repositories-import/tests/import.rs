use fs_module_repositories_import::{
    ImportRefused, MAX_BYTES, PinnedOwner, SourceLine, read_crate_sources, read_pinned_owners,
};
use fs_module_repositories_rules::Refusal;

const REGISTRY: &str = "https://github.com/FreeSynergy-Net/fs-core-registry";

fn one(name: &str, repository: &str) -> String {
    format!("[[crate]]\nname = \"{name}\"\nrepository = \"{repository}\"\n")
}

fn pin(name: &str, repo: &str) -> String {
    format!("[[pin]]\nname = \"{name}\"\nrepo = \"{repo}\"\n")
}

#[test]
fn the_crate_sources_list_is_read() {
    let text = format!(
        "# comment\n{}\n{}",
        one("fs-core-value", REGISTRY),
        one(
            "fs-core-os",
            "https://github.com/FreeSynergy-Net/fs-core-os"
        )
    );
    let lines = read_crate_sources(&text).unwrap();
    assert_eq!(lines.len(), 2);
    assert_eq!(
        lines[0],
        SourceLine {
            crate_name: "fs-core-value".into(),
            repository: REGISTRY.into()
        }
    );
}

#[test]
fn an_empty_list_is_an_empty_result() {
    assert_eq!(read_crate_sources("").unwrap(), vec![]);
    assert_eq!(read_pinned_owners("changed_by = \"x\"\n").unwrap(), vec![]);
}

#[test]
fn a_crate_listed_twice_refuses_the_whole_list_also_by_cargo_name_rules() {
    let twice = format!(
        "{}{}",
        one("fs_core-Value", REGISTRY),
        one("fs-core-value", REGISTRY)
    );
    let refused = read_crate_sources(&twice).unwrap_err();
    assert_eq!(refused, ImportRefused::Duplicate("fs-core-value".into()));
    assert_eq!(refused.code(), "import-duplicate");
}

#[test]
fn a_name_outside_the_grammar_is_refused_not_a_second_key() {
    for bad in [
        " fs-core-value",
        "fs-core-value ",
        "fs core",
        "",
        "1fs",
        "-fs",
        "fs.core",
        "fs-\u{e4}",
        &"a".repeat(65),
    ] {
        let refused = read_crate_sources(&one(bad, REGISTRY)).unwrap_err();
        assert_eq!(refused, ImportRefused::NameForm(bad.to_owned()), "{bad:?}");
    }
    assert_eq!(
        read_pinned_owners(&pin(" fs-x", "FreeSynergy-Net/fs-x"))
            .unwrap_err()
            .code(),
        "import-name-form"
    );
}

#[test]
fn a_source_repository_has_one_form() {
    for bad in [
        "",
        "a",
        "http://github.com/FreeSynergy-Net/x",
        "https://github.com/Other/x",
        "https://github.com/FreeSynergy-Net/",
        "https://github.com/FreeSynergy-Net/x/y",
        "https://github.com/FreeSynergy-Net/x y",
        "https://github.com/FreeSynergy-Net/.x",
        "https://github.com/FreeSynergy-Net/x.git/",
        "FreeSynergy-Net/x",
    ] {
        assert_eq!(
            read_crate_sources(&one("fs-x", bad)).unwrap_err(),
            ImportRefused::RepositoryForm(bad.to_owned()),
            "{bad:?}"
        );
    }
}

#[test]
fn a_pinned_repository_has_one_form() {
    for bad in [
        "https://github.com/FreeSynergy-Net/x",
        "Other/x",
        "FreeSynergy-Net/",
        "FreeSynergy-Net/x/y",
        "FreeSynergy-Net/x y",
    ] {
        assert_eq!(
            read_pinned_owners(&pin("fs-x", bad)).unwrap_err(),
            ImportRefused::RepositoryForm(bad.to_owned()),
            "{bad:?}"
        );
    }
}

#[test]
fn the_rules_own_code_stays() {
    let refused = read_pinned_owners("[[pin]]\nname = \"fs-x\"\nrepo = \"\"\n").unwrap_err();
    assert_eq!(refused, ImportRefused::Rule(Refusal::OwnerNeedsRepository));
    assert_eq!(refused.code(), "owner-needs-repository");
}

#[test]
fn unknown_keys_and_broken_text_refuse_the_list() {
    assert_eq!(
        read_crate_sources("[[crate]]\nname = \"x\"\n").unwrap_err(),
        ImportRefused::Unreadable
    );
    assert_eq!(
        read_crate_sources("not toml [").unwrap_err(),
        ImportRefused::Unreadable
    );
    let extra_key = format!("{}owner = \"someone\"\n", one("fs-x", REGISTRY));
    assert_eq!(
        read_crate_sources(&extra_key).unwrap_err(),
        ImportRefused::Unreadable
    );
    assert_eq!(
        read_crate_sources("[[crates]]\nname = \"x\"\n").unwrap_err(),
        ImportRefused::Unreadable
    );
    assert_eq!(
        read_pinned_owners("surprise = 1\n").unwrap_err(),
        ImportRefused::Unreadable
    );
}

#[test]
fn a_list_over_the_bound_is_refused_before_it_is_parsed() {
    let big = "#".repeat(MAX_BYTES + 1);
    assert_eq!(
        read_crate_sources(&big).unwrap_err(),
        ImportRefused::TooLarge
    );
    assert_eq!(
        read_pinned_owners(&big).unwrap_err(),
        ImportRefused::TooLarge
    );
    assert!(read_crate_sources(&"#".repeat(MAX_BYTES)).is_ok());
}

#[test]
fn the_pinned_owners_list_is_read() {
    let text = format!(
        "changed_by = \"notes\"\n\n{}",
        pin(
            "fs-connection-contract",
            "FreeSynergy-Net/fs-core-connections"
        )
    );
    assert_eq!(
        read_pinned_owners(&text).unwrap(),
        vec![PinnedOwner {
            crate_name: "fs-connection-contract".into(),
            repository: "FreeSynergy-Net/fs-core-connections".into()
        }]
    );
}

#[test]
fn a_pin_is_listed_once() {
    let twice = format!(
        "{}{}",
        pin("fs-x", "FreeSynergy-Net/a"),
        pin("FS_X", "FreeSynergy-Net/b")
    );
    assert_eq!(
        read_pinned_owners(&twice).unwrap_err(),
        ImportRefused::Duplicate("FS_X".into())
    );
}

// The two real files, copied at a pinned commit: the file of the Repository repository at 5ea0eb1d (its allow list of crate sources) and the
// pinned-owners file of the old tool at 54912ab2 (only its change note is replaced by one neutral line). They must keep reading.
const REAL_SOURCES: &str = include_str!("data/crate-sources.repository-5ea0eb1d.toml");
const REAL_PINS: &str = include_str!("data/crate-owners-pinned.tool-54912ab2.toml");

#[test]
fn the_real_crate_sources_file_reads() {
    let lines = read_crate_sources(REAL_SOURCES).unwrap();
    assert_eq!(lines.len(), 72);
    assert!(
        lines
            .iter()
            .any(|line| line.crate_name == "fs-core-operators")
    );
}

#[test]
fn the_real_pinned_owners_file_reads() {
    let pins = read_pinned_owners(REAL_PINS).unwrap();
    assert_eq!(pins.len(), 87);
    assert!(
        pins.iter()
            .any(|pin| pin.crate_name == "fs-connection-contract"
                && pin.repository == "FreeSynergy-Net/fs-core-connections")
    );
}
