//! Rows of the small domain: the floor, the read state, the source list and the schedule.
//!
//! Pattern: Table of rows - one line per rule, the code of the refusal where it refuses.

mod common;

use common::{id, stamp};
use fs_module_repository_kinds::{AddressType, KindEntry, KindRegistry, Provenance};
use fs_module_repository_signed::{
    FloorRefused, Floors, IntervalTooShort, MIN_INTERVAL, Moment, ReadRefused, ReadState, Schedule,
    Serial, SourceId, SourceList, SourceRefused,
};

#[test]
fn the_floor_moves_only_through_an_admitted_proof_and_never_down() {
    let mut floors = Floors::new();
    let source = id("ours");
    let five = floors
        .admit(&source, stamp(5, 900, 2_000, 1), Moment(1_000))
        .expect("first");
    // admitting changes nothing until the proof is applied
    assert_eq!(floors.of(&source), None);
    floors.advance(&five);
    assert_eq!(floors.of(&source).map(|s| s.serial), Some(Serial(5)));
    // a proof made before another read advanced the floor cannot lower it
    let six = floors
        .admit(&source, stamp(6, 950, 2_000, 2), Moment(1_000))
        .expect("six");
    floors.advance(&six);
    floors.advance(&five);
    assert_eq!(floors.of(&source).map(|s| s.serial), Some(Serial(6)));
    // floors are per source
    assert_eq!(floors.of(&id("other")), None);
    assert_eq!(
        floors
            .admit(&id("other"), stamp(1, 100, 2_000, 3), Moment(1_000))
            .map(|a| a.stamp().serial),
        Ok(Serial(1))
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
    ]
    .map(FloorRefused::code);
    assert_eq!(
        codes,
        [
            "floor-rollback",
            "floor-mixed",
            "floor-backdated",
            "floor-expired",
            "floor-bad-validity"
        ]
    );
}

#[test]
fn a_read_begins_only_when_none_runs_and_ends_only_from_a_running_read() {
    let serial = Serial(3);
    assert_eq!(ReadState::NeverRead.begin(), Ok(ReadState::Reading));
    assert_eq!(ReadState::Accepted(serial).begin(), Ok(ReadState::Reading));
    assert!(ReadState::Reading.begin().is_err());
    assert_eq!(
        ReadState::Reading.accept(serial),
        Ok(ReadState::Accepted(serial))
    );
    assert_eq!(
        ReadState::Reading.refuse(ReadRefused::Fetch),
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
