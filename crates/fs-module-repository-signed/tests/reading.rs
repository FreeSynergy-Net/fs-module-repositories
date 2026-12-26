//! Rows of the one verified read: the order of the steps and one red row per attack.
//!
//! Pattern: Table of rows - each row builds the ports, reads, and checks the code of the refusal, the state, the floor, the kept catalog
//! and which ports were reached.

mod common;

use common::{FakeFetch, FakeParse, FakeTrust, MemoryKeep, id, nothing_moved, run, stamp};
use fs_module_repository_signed::{Failed, ReadState, Serial};

#[test]
fn a_good_first_read_is_accepted_and_moves_the_floor_the_state_and_the_kept_catalog_together() {
    let (fetch, trust, parse) = (
        FakeFetch::signed(),
        FakeTrust::good(),
        FakeParse::giving(stamp(5, 900, 2_000, 1)),
    );
    let mut keep = MemoryKeep::default();
    assert_eq!(run(&fetch, &trust, &parse, &mut keep), Ok(5));
    assert_eq!(
        keep.floors.of(&id("ours")).map(|s| s.serial),
        Some(Serial(5))
    );
    assert_eq!(keep.state_of("ours"), ReadState::Accepted(Serial(5)));
    assert_eq!(
        keep.kept.get(&id("ours")).map(String::as_str),
        Some("catalog-5")
    );
    // the same catalog again is read again (same serial, same digest) and changes nothing
    assert_eq!(run(&fetch, &trust, &parse, &mut keep), Ok(5));
}

#[test]
fn a_bad_signature_never_reaches_the_parse_and_moves_nothing() {
    let (fetch, parse) = (
        FakeFetch::signed(),
        FakeParse::giving(stamp(5, 900, 2_000, 1)),
    );
    let trust = FakeTrust {
        verdict: Err(Failed),
        ..FakeTrust::good()
    };
    let mut keep = MemoryKeep::default();
    assert_eq!(
        run(&fetch, &trust, &parse, &mut keep),
        Err("read-signature")
    );
    assert_eq!(
        parse.calls.get(),
        0,
        "unsigned or badly signed bytes never reach the format"
    );
    nothing_moved(&keep, None);
}

#[test]
fn an_unsigned_catalog_is_refused_before_the_verify_and_before_the_parse() {
    let mut fetch = FakeFetch::signed();
    fetch.answer = Ok(fs_module_repository_signed::Fetched {
        bytes: b"catalog".to_vec(),
        signature: Vec::new(),
    });
    let (trust, parse) = (
        FakeTrust::good(),
        FakeParse::giving(stamp(5, 900, 2_000, 1)),
    );
    let mut keep = MemoryKeep::default();
    assert_eq!(
        run(&fetch, &trust, &parse, &mut keep),
        Err("read-signature")
    );
    assert_eq!((trust.calls.get(), parse.calls.get()), (0, 0));
}

#[test]
fn a_failed_fetch_and_a_failed_parse_are_refused_and_move_nothing() {
    let mut keep = MemoryKeep::default();
    let mut fetch = FakeFetch::signed();
    fetch.answer = Err(Failed);
    let (trust, parse) = (
        FakeTrust::good(),
        FakeParse::giving(stamp(5, 900, 2_000, 1)),
    );
    assert_eq!(run(&fetch, &trust, &parse, &mut keep), Err("read-fetch"));
    let bad_parse = FakeParse {
        answer: Err(Failed),
        ..FakeParse::giving(stamp(5, 900, 2_000, 1))
    };
    assert_eq!(
        run(&FakeFetch::signed(), &trust, &bad_parse, &mut keep),
        Err("read-parse")
    );
    nothing_moved(&keep, None);
}

#[test]
fn the_floor_is_written_last_a_failing_keep_leaves_the_floor_where_it_was() {
    let (fetch, trust) = (FakeFetch::signed(), FakeTrust::good());
    let mut keep = MemoryKeep::default();
    run(
        &fetch,
        &trust,
        &FakeParse::giving(stamp(5, 900, 2_000, 1)),
        &mut keep,
    )
    .expect("first");
    keep.commit_fails = true;
    assert_eq!(
        run(
            &fetch,
            &trust,
            &FakeParse::giving(stamp(6, 950, 2_000, 2)),
            &mut keep
        ),
        Err("read-keep")
    );
    assert_eq!(
        keep.floors.of(&id("ours")).map(|s| s.serial),
        Some(Serial(5)),
        "the floor did not move"
    );
    assert_eq!(
        keep.kept.get(&id("ours")).map(String::as_str),
        Some("catalog-5")
    );
}
