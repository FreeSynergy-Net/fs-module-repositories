//! Rows of the small domain: the floor, the read state, the source list and the schedule.
//!
//! Pattern: Table of rows - one line per rule, the code of the refusal where it refuses.

mod common;

use common::{id, stamp};
use fs_module_repository_kinds::{AddressType, KindEntry, KindRegistry, Provenance};
use fs_module_repository_signed::{
    CLOCK_SKEW, Facts, FloorRefused, Floors, IntervalTooShort, MIN_INTERVAL, Moment, READ_TIMEOUT,
    ReadRefused, ReadState, Schedule, Serial, SourceId, SourceList, SourceRefused,
};

#[test]
fn the_public_check_changes_nothing_and_a_floor_moves_only_through_a_proof_of_the_flow() {
    let floors = Floors::new();
    let source = id("ours");
    let wanted = stamp(5, 900, 2_000, 1);
    let stamp_of = |w: &common::Wanted| fs_module_repository_signed::Stamp {
        serial: w.facts.serial,
        issued: w.facts.issued,
        expires: w.facts.expires,
        digest: fs_module_repository_signed::Digest([w.digest; 32]),
    };
    assert_eq!(
        floors.check(&source, stamp_of(&wanted), Moment(1_000)),
        Ok(())
    );
    assert_eq!(floors.of(&source), None, "a check never moves a floor");
    // the attacks, as pure checks
    let against = |floor: &Floors, w: common::Wanted, now: i64| {
        floor
            .check(&source, stamp_of(&w), Moment(now))
            .map_err(FloorRefused::code)
    };
    assert_eq!(
        against(&floors, stamp(5, 900, 800, 1), 1_000),
        Err("floor-bad-validity")
    );
    assert_eq!(
        against(&floors, stamp(5, 900, 999, 1), 1_000),
        Err("floor-expired")
    );
    // a catalog issued in the future (beyond the skew) is refused: it would make every later catalog backdated
    assert_eq!(
        against(&floors, stamp(5, 1_000 + CLOCK_SKEW + 1, 9_000, 1), 1_000),
        Err("floor-future-issue")
    );
    assert_eq!(
        against(&floors, stamp(5, 1_000 + CLOCK_SKEW, 9_000, 1), 1_000),
        Ok(())
    );
}

#[test]
fn every_floor_refusal_has_its_own_code() {
    let codes = [
        FloorRefused::Rollback,
        FloorRefused::Mixed,
        FloorRefused::Backdated,
        FloorRefused::Expired,
        FloorRefused::BadValidity,
        FloorRefused::FutureIssue,
    ]
    .map(FloorRefused::code);
    assert_eq!(
        codes,
        [
            "floor-rollback",
            "floor-mixed",
            "floor-backdated",
            "floor-expired",
            "floor-bad-validity",
            "floor-future-issue"
        ]
    );
}

#[test]
fn a_recent_read_blocks_another_and_a_lost_one_is_replaced_or_recovered_as_interrupted() {
    let (serial, now) = (Serial(3), Moment(1_000));
    assert_eq!(ReadState::NeverRead.begin(now), Ok(ReadState::Reading(now)));
    assert_eq!(
        ReadState::Accepted(serial).begin(now),
        Ok(ReadState::Reading(now))
    );
    // a read that runs blocks a second one, until the timeout: then it counts as lost with its process
    let running = ReadState::Reading(now);
    assert!(running.begin(Moment(now.0 + READ_TIMEOUT - 1)).is_err());
    let later = Moment(now.0 + READ_TIMEOUT);
    assert_eq!(running.begin(later), Ok(ReadState::Reading(later)));
    // found at the start of the process, a running read is over: interrupted, and the source can be read again
    let found = running.recover();
    assert_eq!(found, ReadState::Refused(ReadRefused::Interrupted));
    assert_eq!(found.begin(now), Ok(ReadState::Reading(now)));
    assert_eq!(
        ReadState::Accepted(serial).recover(),
        ReadState::Accepted(serial)
    );
    assert_eq!(ReadState::NeverRead.recover(), ReadState::NeverRead);
}

#[test]
fn a_read_ends_only_from_a_running_read() {
    let serial = Serial(3);
    let running = ReadState::Reading(Moment(5));
    assert_eq!(running.accept(serial), Ok(ReadState::Accepted(serial)));
    assert_eq!(
        running.refuse(ReadRefused::Fetch),
        Ok(ReadState::Refused(ReadRefused::Fetch))
    );
    // nothing is accepted or refused that was not read
    for idle in [
        ReadState::NeverRead,
        ReadState::Accepted(serial),
        ReadState::Refused(ReadRefused::Parse),
    ] {
        assert!(idle.accept(serial).is_err(), "{idle:?}");
        assert!(idle.refuse(ReadRefused::Fetch).is_err(), "{idle:?}");
    }
}

#[test]
fn the_facts_of_a_format_with_an_optional_expiry_are_refused_without_one() {
    let (serial, issued) = (Serial(1), Moment(10));
    assert!(Facts::from_optional(serial, issued, None).is_err());
    assert_eq!(
        Facts::from_optional(serial, issued, Some(Moment(20))),
        Ok(Facts {
            serial,
            issued,
            expires: Moment(20)
        })
    );
}

fn list() -> (KindRegistry, SourceList) {
    let mut kinds = KindRegistry::new();
    let catalog = KindEntry::new(
        "catalog",
        &[AddressType::InternetAddress],
        Some("package-catalog"),
    )
    .expect("entry");
    kinds
        .contribute(catalog, Provenance::Other)
        .expect("catalog");
    let list = SourceList::new(
        &kinds,
        "catalog",
        ("ours", "https://repository.example.org/catalog"),
    )
    .expect("list");
    (kinds, list)
}

fn code<T>(answer: Result<T, SourceRefused>) -> &'static str {
    answer.err().map_or("ok", SourceRefused::code)
}

#[test]
fn the_reference_source_is_there_from_the_start_and_cannot_be_removed_or_switched_off() {
    let (_, mut sources) = list();
    let ours = id("ours");
    assert!(
        sources
            .get(&ours)
            .is_some_and(|s| s.is_reference() && s.enabled())
    );
    assert_eq!(code(sources.remove(&ours)), "source-reference");
    assert_eq!(code(sources.switch(&ours, false)), "source-reference");
    assert_eq!(code(sources.switch(&ours, true)), "ok");
    assert!(sources.get(&ours).is_some());
}

#[test]
fn a_source_is_added_with_a_checked_address_switched_and_removed() {
    let (kinds, mut sources) = list();
    assert_eq!(
        code(sources.add(&kinds, "mirror", "https://mirror.example.org/catalog")),
        "ok"
    );
    let mirror = id("mirror");
    assert_eq!(code(sources.switch(&mirror, false)), "ok");
    assert!(
        sources
            .get(&mirror)
            .is_some_and(|s| !s.enabled() && !s.is_reference())
    );
    assert_eq!(code(sources.remove(&mirror)), "ok");
    assert_eq!(sources.all().len(), 1);
    assert_eq!(code(sources.remove(&mirror)), "source-unknown");
    assert_eq!(code(sources.switch(&mirror, true)), "source-unknown");
}

#[test]
fn an_address_the_kind_does_not_admit_and_a_bad_or_taken_name_are_refused_and_nothing_is_added() {
    let (kinds, mut sources) = list();
    for (name, address, want) in [
        ("a", "https://127.0.0.1/x", "address-local-place"),
        ("b", "https://10.0.0.5/x", "address-local-place"),
        ("c", "ssh://git@example.org/x", "kind-scheme-not-allowed"),
        ("d", "http://example.org/x", "address-scheme"),
        (
            "e",
            "https://user:secret@example.org/x",
            "address-credentials",
        ),
        ("f", "https://2130706433/x", "address-host"),
        ("Bad Name", "https://example.org/x", "source-name"),
        ("ours", "https://other.example.org/x", "source-taken"),
    ] {
        assert_eq!(
            code(sources.add(&kinds, name, address)),
            want,
            "{name} {address}"
        );
    }
    assert_eq!(sources.all().len(), 1);
    // a list of a kind that does not exist cannot be made, and neither one whose reference address is refused
    assert_eq!(
        code(SourceList::new(
            &kinds,
            "nothing",
            ("ours", "https://example.org/x")
        )),
        "kind-unknown"
    );
    assert_eq!(
        code(SourceList::new(
            &kinds,
            "catalog",
            ("ours", "https://127.0.0.1/x")
        )),
        "address-local-place"
    );
    assert!(SourceId::new("").is_err() && SourceId::new(&"a".repeat(65)).is_err());
}

#[test]
fn the_schedule_is_off_by_default_has_a_least_interval_and_only_moves_forward() {
    assert_eq!(Schedule::default(), Schedule::Off);
    assert!(!Schedule::Off.due(Moment(i64::MAX)));
    assert_eq!(
        Schedule::every(MIN_INTERVAL - 1, Moment(0)),
        Err(IntervalTooShort)
    );
    let schedule = Schedule::every(MIN_INTERVAL, Moment(1_000)).expect("schedule");
    assert!(!schedule.due(Moment(1_059)) && schedule.due(Moment(1_060)));
    // after a read the next one is one interval later, never earlier than before
    assert_eq!(
        schedule.after_read(Moment(1_100)),
        Schedule::Every {
            seconds: 60,
            next: Moment(1_160)
        }
    );
    assert_eq!(schedule.after_read(Moment(0)), schedule);
    assert_eq!(Schedule::Off.after_read(Moment(5)), Schedule::Off);
}

#[test]
fn a_removed_name_is_retired_for_good_so_a_new_source_cannot_inherit_its_keys_or_floor() {
    let (kinds, mut sources) = list();
    sources
        .add(&kinds, "mirror", "https://mirror.example.org/catalog")
        .expect("add");
    sources.remove(&id("mirror")).expect("remove");
    assert_eq!(sources.retired(), [id("mirror")]);
    // the same name at another address (or the same one) is refused for good; another name is fine
    assert_eq!(
        code(sources.add(&kinds, "mirror", "https://evil.example.net/catalog")),
        "source-retired"
    );
    assert_eq!(
        code(sources.add(&kinds, "mirror", "https://mirror.example.org/catalog")),
        "source-retired"
    );
    assert_eq!(
        code(sources.add(&kinds, "mirror-2", "https://mirror.example.org/catalog")),
        "ok"
    );
    assert_eq!(sources.all().len(), 2);
}
