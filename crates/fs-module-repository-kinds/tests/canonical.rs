//! Kit rows of the canonical form of an address: scheme and host in lower case, no trailing dot, no default port, a port as a number,
//! a v6 literal compressed, a fragment refused; the user part, path and query keep their case.
//!
//! Pattern: Table-driven test - one row per spelling.

use fs_module_repository_kinds::{Address, AddressType};

fn local(text: &str) -> Result<Address, &'static str> {
    Address::parse(AddressType::LocalPath, text)
        .map_err(fs_module_repository_kinds::AddressRefused::code)
}

fn internet(text: &str) -> Result<Address, &'static str> {
    Address::parse(AddressType::InternetAddress, text)
        .map_err(fs_module_repository_kinds::AddressRefused::code)
}

#[test]
fn an_internet_address_is_stored_in_one_canonical_form_and_two_spellings_are_equal() {
    let plain = internet("https://example.org/Repo.git?Ref=Main").expect("an address");
    let spelled = internet("HTTPS://Example.ORG/Repo.git?Ref=Main").expect("an address");
    assert_eq!(plain, spelled, "scheme and host in any case are one place");
    assert_eq!(
        spelled.as_str(),
        "https://example.org/Repo.git?Ref=Main",
        "the path and the query keep their case"
    );
    let ssh = internet("SSH://Git@Host.Example:2222/Org/Repo").expect("an address");
    assert_eq!(
        ssh.as_str(),
        "ssh://Git@host.example:2222/Org/Repo",
        "the user part keeps its case, the host does not"
    );
    let v6 = internet("https://[2606:4700:4700::ABCD]:8443/x").expect("an address");
    assert_eq!(v6.as_str(), "https://[2606:4700:4700::abcd]:8443/x");
    assert_ne!(
        internet("https://example.org/Repo").expect("an address"),
        internet("https://example.org/repo").expect("an address")
    );
}

#[test]
fn a_local_path_is_stored_as_given() {
    let path = local("/Srv/Data/Repo").expect("a path");
    assert_eq!(path.as_str(), "/Srv/Data/Repo");
}

#[test]
fn a_trailing_dot_and_the_default_port_are_no_second_spelling() {
    let plain = internet("https://example.org/x").expect("an address");
    for spelled in [
        "https://example.org./x",
        "https://example.org:443/x",
        "HTTPS://EXAMPLE.ORG.:0443/x",
    ] {
        let other = internet(spelled).expect("an address");
        assert_eq!(other, plain, "{spelled}");
        assert_eq!(other.as_str(), "https://example.org/x", "{spelled}");
    }
    assert_eq!(
        internet("ssh://git@host.example:22/o/r")
            .expect("an address")
            .as_str(),
        "ssh://git@host.example/o/r"
    );
    assert_eq!(
        internet("https://example.org:8443/x")
            .expect("an address")
            .as_str(),
        "https://example.org:8443/x",
        "another port stays"
    );
    assert_eq!(
        internet("ssh://git@host.example:443/o/r")
            .expect("an address")
            .as_str(),
        "ssh://git@host.example:443/o/r",
        "443 is no default of ssh"
    );
    assert_eq!(
        internet("https://example.org:22/x")
            .expect("an address")
            .as_str(),
        "https://example.org:22/x",
        "22 is no default of https"
    );
    assert_eq!(
        internet("https://[2606:4700:4700::1111]:443/x")
            .expect("an address")
            .as_str(),
        "https://[2606:4700:4700::1111]/x"
    );
}

#[test]
fn a_fragment_is_refused_so_a_stored_address_passes_the_connection_endpoint() {
    for text in [
        "https://example.org/x#frag",
        "https://example.org#frag",
        "https://example.org/x?q=1#frag",
        "ssh://git@host.example/o/r#x",
    ] {
        assert_eq!(internet(text), Err("address-fragment"), "{text}");
    }
}

#[test]
fn a_port_is_written_as_a_number_and_a_v6_literal_in_its_compressed_form() {
    assert_eq!(
        internet("https://example.org:0080/x")
            .expect("an address")
            .as_str(),
        "https://example.org:80/x"
    );
    assert_eq!(
        internet("https://example.org:00080/x").expect("an address"),
        internet("https://example.org:80/x").expect("an address")
    );
    assert_eq!(
        internet("https://[2606:4700:0000:0000:0000:0000:0000:1111]/x")
            .expect("an address")
            .as_str(),
        "https://[2606:4700::1111]/x"
    );
    assert_eq!(
        internet("https://[2606:4700:4700::1111]/x").expect("an address"),
        internet("https://[2606:4700:4700:0:0:0:0:1111]/x").expect("an address")
    );
}
