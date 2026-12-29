use fs_module_repositories_import::{
    ImportRefused, PinnedOwner, SourceLine, read_crate_sources, read_pinned_owners,
};

#[test]
fn the_crate_sources_list_is_read() {
    let text = "# comment\n[[crate]]\nname = \"fs-core-value\"\nrepository = \"https://github.com/FreeSynergy-Net/fs-core-registry\"\n\n[[crate]]\nname = \"fs-core-os\"\nrepository = \"https://github.com/FreeSynergy-Net/fs-core-os\"\n";
    let lines = read_crate_sources(text).unwrap();
    assert_eq!(lines.len(), 2);
    assert_eq!(
        lines[0],
        SourceLine {
            crate_name: "fs-core-value".into(),
            repository: "https://github.com/FreeSynergy-Net/fs-core-registry".into()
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
    let twice = "[[crate]]\nname = \"fs_core-Value\"\nrepository = \"a\"\n[[crate]]\nname = \"fs-core-value\"\nrepository = \"b\"\n";
    let refused = read_crate_sources(twice).unwrap_err();
    assert_eq!(refused, ImportRefused::Duplicate("fs-core-value".into()));
    assert_eq!(refused.code(), "import-duplicate");
}

#[test]
fn empty_and_broken_lines_are_refused() {
    assert_eq!(
        read_crate_sources("[[crate]]\nname = \"\"\nrepository = \"a\"\n").unwrap_err(),
        ImportRefused::EmptyField
    );
    assert_eq!(
        read_crate_sources("[[crate]]\nname = \"x\"\nrepository = \"\"\n").unwrap_err(),
        ImportRefused::EmptyField
    );
    assert_eq!(
        read_crate_sources("[[crate]]\nname = \"x\"\n").unwrap_err(),
        ImportRefused::Unreadable
    );
    assert_eq!(
        read_crate_sources("not toml [").unwrap_err(),
        ImportRefused::Unreadable
    );
}

#[test]
fn the_pinned_owners_list_is_read() {
    let text = "changed_by = \"notes\"\n\n[[pin]]\nname = \"fs-connection-contract\"\nrepo = \"FreeSynergy-Net/fs-core-connections\"\n";
    assert_eq!(
        read_pinned_owners(text).unwrap(),
        vec![PinnedOwner {
            crate_name: "fs-connection-contract".into(),
            repository: "FreeSynergy-Net/fs-core-connections".into()
        }]
    );
}

#[test]
fn a_pin_needs_its_repository_and_is_listed_once() {
    assert_eq!(
        read_pinned_owners("[[pin]]\nname = \"x\"\nrepo = \"\"\n").unwrap_err(),
        ImportRefused::EmptyField
    );
    let twice = "[[pin]]\nname = \"x\"\nrepo = \"a/b\"\n[[pin]]\nname = \"X\"\nrepo = \"a/c\"\n";
    assert_eq!(
        read_pinned_owners(twice).unwrap_err(),
        ImportRefused::Duplicate("X".into())
    );
}
