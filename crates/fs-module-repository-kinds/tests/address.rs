//! Rows of the address: the closed type of two and what each type refuses.
//!
//! Pattern: Table of rows - one line per case, the code of the refusal where it refuses.

use fs_module_repository_kinds::{Address, AddressType, HostClass, Scheme};

fn local(text: &str) -> Result<Address, &'static str> {
    Address::parse(AddressType::LocalPath, text)
        .map_err(fs_module_repository_kinds::AddressRefused::code)
}

fn internet(text: &str) -> Result<Address, &'static str> {
    Address::parse(AddressType::InternetAddress, text)
        .map_err(fs_module_repository_kinds::AddressRefused::code)
}

#[test]
fn the_address_type_is_closed_to_two_words() {
    assert_eq!(AddressType::ALL.len(), 2);
    assert_eq!(
        AddressType::from_word("local-path"),
        Some(AddressType::LocalPath)
    );
    assert_eq!(
        AddressType::from_word("internet-address"),
        Some(AddressType::InternetAddress)
    );
    assert_eq!(AddressType::from_word("cloud"), None);
}

#[test]
fn a_local_path_is_absolute_and_has_no_parent_segment_or_control_character() {
    assert!(local("/srv/data/repo").is_ok());
    assert!(local("C:\\Users\\me\\repo").is_ok());
    assert_eq!(local("repo/data"), Err("address-not-absolute"));
    // UNC and device paths are network or device places, not local ones
    for path in [
        "\\\\host\\share\\x",
        "//host/share/x",
        "\\\\?\\C:\\x",
        "\\\\.\\pipe\\x",
        "//",
        "\\\\",
        "/\\host\\share",
        "\\/host\\share",
        "/\\",
        "\\/",
    ] {
        assert_eq!(local(path), Err("address-network-path"), "{path}");
    }
    assert_eq!(local("/srv/../etc"), Err("address-parent-segment"));
    assert_eq!(local("C:\\a\\..\\b"), Err("address-parent-segment"));
    assert_eq!(local("/srv/a\0b"), Err("address-bad-character"));
    assert_eq!(local("/srv/a b"), Err("address-bad-character"));
    assert_eq!(local(""), Err("address-empty"));
    assert_eq!(
        local(&format!("/{}", "a".repeat(2048))),
        Err("address-too-long")
    );
}

#[test]
fn an_internet_address_has_an_allowed_scheme_a_host_and_no_password() {
    assert!(internet("https://example.org/repo.git").is_ok());
    assert!(internet("ssh://git@example.org:2222/repo").is_ok());
    assert!(internet("https://example.org:443").is_ok());
    assert!(internet("https://[2001:db8::1]:8443/x").is_ok());
    assert_eq!(internet("http://example.org"), Err("address-scheme"));
    assert_eq!(internet("file:///etc/passwd"), Err("address-scheme"));
    assert_eq!(internet("example.org/repo"), Err("address-scheme"));
    assert_eq!(
        internet("https://user:secret@example.org"),
        Err("address-credentials")
    );
    assert_eq!(
        internet("https://user@example.org"),
        Err("address-credentials")
    );
    assert_eq!(
        internet("ssh://git:token@example.org"),
        Err("address-credentials")
    );
    assert_eq!(internet("https://"), Err("address-host"));
    assert_eq!(
        internet("https://exa mple.org"),
        Err("address-bad-character")
    );
    assert_eq!(internet("https://ex%61mple.org"), Err("address-host"));
    assert_eq!(internet("https://example.org:99999"), Err("address-port"));
    assert_eq!(internet("https://example.org:"), Err("address-port"));
    assert_eq!(internet("https://::1/x"), Err("address-host"));
    assert_eq!(internet("https://[fe80::1%25eth0]/x"), Err("address-host"));
    assert_eq!(internet("https://[fe80::1%eth0]/x"), Err("address-host"));
    assert_eq!(
        internet("SSH://git@example.org/x").map(|a| a.scheme()),
        Ok(Some(Scheme::Ssh))
    );
}

#[test]
fn a_host_that_is_no_ip_literal_but_ends_in_a_number_is_refused_because_resolvers_read_it_as_an_address()
 {
    for host in [
        "127.1",
        "127.0.1",
        "10.1",
        "0x7f.0.0.1",
        "0x7f.1",
        "0X7F.1",
        "0177.0.0.1",
        "127.000.000.001",
        "2130706433",
        "0x7f000001",
        "127.0.0.1.",
        "example.1",
        "a.b.0x10",
        "1",
    ] {
        assert_eq!(
            internet(&format!("https://{host}/x")),
            Err("address-host"),
            "{host}"
        );
    }
    // an empty label is refused anywhere but as one trailing dot
    for host in ["a..b", "127.0.0.1..", "example.org..", "..", "a...b"] {
        assert_eq!(
            internet(&format!("https://{host}/x")),
            Err("address-host"),
            "{host}"
        );
    }
    // a name whose LAST label is a word stays a name, a canonical dotted quad stays an address
    assert!(internet("https://1.example.org/x").is_ok());
    assert!(internet("https://example.org./x").is_ok());
    assert!(internet("https://8.8.8.8/x").is_ok());
}

#[test]
fn every_range_that_is_no_place_for_a_repository_is_classed_by_its_address_or_by_the_v4_it_carries()
{
    let class = |text: &str| {
        internet(text)
            .expect("address")
            .host_class()
            .expect("class")
    };
    for (host, want) in [
        ("0.0.0.0", HostClass::Reserved),
        ("0.1.2.3", HostClass::Reserved),
        ("255.255.255.255", HostClass::Reserved),
        ("224.0.0.1", HostClass::Reserved),
        ("239.255.255.250", HostClass::Reserved),
        ("240.0.0.1", HostClass::Reserved),
        ("198.18.0.1", HostClass::Reserved),
        ("198.19.255.255", HostClass::Reserved),
        ("198.20.0.1", HostClass::Public),
        ("[::]", HostClass::Reserved),
        ("[ff02::1]", HostClass::Reserved),
        ("[::127.0.0.1]", HostClass::Loopback),
        ("[::7f00:1]", HostClass::Loopback),
        ("[::10.0.0.1]", HostClass::Private),
        ("[::8.8.8.8]", HostClass::Public),
        ("[64:ff9b::7f00:1]", HostClass::Loopback),
        ("[64:ff9b::a00:1]", HostClass::Private),
        ("[64:ff9b::808:808]", HostClass::Public),
        ("[64:ff9b:1::1]", HostClass::Private),
        ("[2002:7f00:1::1]", HostClass::Loopback),
        ("[2002:c0a8:101::]", HostClass::Private),
        ("[2002:808:808::]", HostClass::Public),
        (
            "[2001:0:4136:e378:8000:63bf:3fff:fdd2]",
            HostClass::Reserved,
        ),
        ("[fec0::1]", HostClass::Private),
        ("[2001:db8::1]", HostClass::Public),
    ] {
        assert_eq!(class(&format!("https://{host}/x")), want, "{host}");
    }
}

#[test]
fn the_host_of_an_internet_address_is_classified_by_its_literal_form() {
    let class = |text: &str| {
        internet(text)
            .expect("address")
            .host_class()
            .expect("class")
    };
    assert_eq!(class("https://example.org"), HostClass::Public);
    assert_eq!(class("https://93.184.216.34/x"), HostClass::Public);
    assert_eq!(class("https://127.0.0.1/x"), HostClass::Loopback);
    assert_eq!(class("https://localhost:8080"), HostClass::Loopback);
    assert_eq!(class("https://repo.localhost"), HostClass::Loopback);
    assert_eq!(class("https://[::1]/x"), HostClass::Loopback);
    assert_eq!(class("https://0.0.0.0/x"), HostClass::Reserved);
    assert_eq!(
        class("https://169.254.169.254/latest"),
        HostClass::LinkLocal
    );
    assert_eq!(class("https://[fe80::1]/x"), HostClass::LinkLocal);
    assert_eq!(class("https://10.0.0.5"), HostClass::Private);
    assert_eq!(class("https://172.16.3.4"), HostClass::Private);
    assert_eq!(class("https://192.168.1.1"), HostClass::Private);
    assert_eq!(class("https://100.64.0.1"), HostClass::Private);
    assert_eq!(class("https://[fd00::1]/x"), HostClass::Private);
    assert_eq!(class("https://[::ffff:10.0.0.1]/x"), HostClass::Private);
    assert_eq!(class("https://nas.local"), HostClass::Private);
    assert_eq!(class("https://intranet"), HostClass::Private);
    assert_eq!(class("https://172.32.0.1"), HostClass::Public);
    assert!(
        Address::parse(AddressType::LocalPath, "/x")
            .expect("path")
            .host_class()
            .is_none()
    );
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
