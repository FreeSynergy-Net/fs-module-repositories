//! Rows of the schema-2 parse: the facts come from the catalog root in seconds, schema 1 and a missing serial, issue time or expiry are
//! refused, a catalog that is not a catalog is refused, and a control twin of each refusal reads.
//!
//! Pattern: Specification rows (one refusal, one control twin that reads).

use fs_module_repository_signed::{Failed, Moment, Parse as _, Serial};

use crate::SchemaTwoParse;

fn file(attributes: &str) -> Vec<u8> {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<components version=\"1.0\" origin=\"freesynergy\" {attributes}>\n<component type=\"desktop-application\"><id>one</id><name>One</name><summary>One</summary></component>\n</components>\n"
    )
    .into_bytes()
}

fn read(attributes: &str) -> Result<(u64, Moment, Moment), Failed> {
    SchemaTwoParse::default()
        .parse(&file(attributes))
        .map(|(_, facts)| (facts.serial.0, facts.issued, facts.expires))
}

#[test]
fn schema_two_gives_serial_issue_and_expiry_in_seconds() {
    assert_eq!(
        read("fs-schema=\"2\" fs-serial=\"7\" fs-issued=\"100\" fs-expires=\"200\""),
        Ok((7, Moment(100), Moment(200)))
    );
    let (catalog, facts) = SchemaTwoParse::default()
        .parse(&file(
            "fs-schema=\"3\" fs-serial=\"9\" fs-issued=\"1\" fs-expires=\"2\"",
        ))
        .expect("schema 3 reads like schema 2");
    assert_eq!(facts.serial, Serial(9));
    assert_eq!(catalog.offers.len(), 1);
}

#[test]
fn schema_one_is_refused_even_when_it_carries_both_times() {
    assert_eq!(
        read("fs-serial=\"7\" fs-issued=\"100\" fs-expires=\"200\""),
        Err(Failed)
    );
    assert_eq!(
        read("fs-schema=\"1\" fs-serial=\"7\" fs-issued=\"100\" fs-expires=\"200\""),
        Err(Failed)
    );
}

#[test]
fn a_missing_serial_issue_or_expiry_is_refused() {
    for attributes in [
        "fs-schema=\"2\" fs-issued=\"100\" fs-expires=\"200\"",
        "fs-schema=\"2\" fs-serial=\"7\" fs-expires=\"200\"",
        "fs-schema=\"2\" fs-serial=\"7\" fs-issued=\"100\"",
        "fs-schema=\"2\" fs-serial=\"7\" fs-issued=\"200\" fs-expires=\"100\"",
        "fs-schema=\"2\" fs-serial=\"7\" fs-issued=\"x\" fs-expires=\"200\"",
    ] {
        assert_eq!(read(attributes), Err(Failed), "{attributes}");
    }
}

#[test]
fn bytes_that_are_no_catalog_are_refused() {
    let parse = SchemaTwoParse::default();
    assert!(parse.parse(b"").is_err());
    assert!(parse.parse(b"<components>").is_err());
    assert!(parse.parse(&[0xff, 0xfe]).is_err());
}

#[test]
fn a_refusal_names_its_reason_and_echoes_nothing() {
    let parse = SchemaTwoParse::default();
    let code = |bytes: &[u8]| parse.read(bytes).err().map(crate::Refusal::code);
    assert_eq!(code(b"<nope"), Some("not-a-catalog"));
    assert_eq!(
        code(&file(
            "fs-serial=\"7\" fs-issued=\"100\" fs-expires=\"200\""
        )),
        Some("schema-unsupported")
    );
    assert_eq!(
        code(&file(
            "fs-schema=\"2\" fs-serial=\"7\" fs-issued=\"200\" fs-expires=\"100\""
        )),
        Some("not-a-catalog"),
        "the format itself refuses an expiry before the issue"
    );
    assert_eq!(
        code(&file(
            "fs-schema=\"3\" fs-serial=\"7\" fs-issued=\"100\" fs-expires=\"100\""
        )),
        Some("not-a-catalog")
    );
}

#[test]
fn an_unknown_later_schema_is_not_read_by_default() {
    assert_eq!(
        read("fs-schema=\"4\" fs-serial=\"7\" fs-issued=\"100\" fs-expires=\"200\""),
        Err(Failed)
    );
    let code = SchemaTwoParse::default()
        .read(&file(
            "fs-schema=\"4\" fs-serial=\"7\" fs-issued=\"100\" fs-expires=\"200\"",
        ))
        .err()
        .map(crate::Refusal::code);
    assert_eq!(
        code,
        Some("schema-unsupported"),
        "a schema the format does not know is refused as a schema, never read"
    );
}

#[test]
fn the_facts_hold_no_digest_and_the_catalog_keeps_its_own_for_information_only() {
    // the digest of the signed bytes is the verify side's word: `Facts` has none, so a lying parse cannot make two catalogs look alike
    let (catalog, facts) = SchemaTwoParse::default()
        .parse(&file(
            "fs-schema=\"2\" fs-serial=\"7\" fs-issued=\"100\" fs-expires=\"200\"",
        ))
        .expect("reads");
    assert_eq!(
        (facts.serial, facts.issued, facts.expires),
        (Serial(7), Moment(100), Moment(200))
    );
    let again = SchemaTwoParse::default()
        .parse(&file(
            "fs-schema=\"2\" fs-serial=\"8\" fs-issued=\"100\" fs-expires=\"200\"",
        ))
        .expect("reads")
        .0;
    assert_ne!(
        catalog.digest, again.digest,
        "two different files, two different information digests"
    );
}

#[test]
fn a_catalog_over_the_limits_is_refused_with_the_code_of_a_non_catalog() {
    let mut big = file("fs-schema=\"2\" fs-serial=\"7\" fs-issued=\"100\" fs-expires=\"200\"");
    big.extend(std::iter::repeat_n(b' ', 9 * 1024 * 1024));
    let code = SchemaTwoParse::default()
        .read(&big)
        .err()
        .map(crate::Refusal::code);
    assert_eq!(code, Some("not-a-catalog"));
}
