//! Rows of the named attacks on a signed repository: rollback, mix-and-match, backdating, freezing and a stale proof at the write.
//!
//! Pattern: Table of rows - each row reads through the fake ports and checks the code of the refusal and that the floor stayed.

mod common;

use common::{FakeFetch, FakeParse, FakeTrust, MemoryKeep, NOW, id, nothing_moved, run, stamp};
use fs_module_repository_signed::{FloorRefused, ReadRefused, ReadState, Serial};

#[test]
fn a_newer_catalog_moves_the_floor_forward() {
    let (fetch, trust) = (FakeFetch::signed(), FakeTrust::good());
    let mut keep = MemoryKeep::default();
    run(
        &fetch,
        &trust,
        &FakeParse::giving(stamp(5, 900, 2_000, 1)),
        &mut keep,
    )
    .expect("first");
    assert_eq!(
        run(
            &fetch,
            &trust,
            &FakeParse::giving(stamp(6, 950, 2_000, 2)),
            &mut keep
        ),
        Ok(6)
    );
    assert_eq!(
        keep.floors.of(&id("ours")).map(|s| s.serial),
        Some(Serial(6))
    );
}

#[test]
fn rollback_an_older_serial_is_refused_and_nothing_moves() {
    let (fetch, trust) = (FakeFetch::signed(), FakeTrust::good());
    let mut keep = MemoryKeep::default();
    run(
        &fetch,
        &trust,
        &FakeParse::giving(stamp(5, 900, 2_000, 1)),
        &mut keep,
    )
    .expect("first");
    assert_eq!(
        run(
            &fetch,
            &trust,
            &FakeParse::giving(stamp(4, 800, 2_000, 9)),
            &mut keep
        ),
        Err("floor-rollback")
    );
    nothing_moved(&keep, Some(5));
    assert_eq!(
        keep.state_of("ours"),
        ReadState::Refused(ReadRefused::Floor(
            fs_module_repository_signed::FloorRefused::Rollback
        ))
    );
}

#[test]
fn mix_and_match_two_different_signed_byte_strings_with_the_same_serial_are_refused_whatever_the_parse_says()
 {
    let trust = FakeTrust::good();
    let mut keep = MemoryKeep::default();
    // the same facts from the format for both reads: only the digest of the VERIFIED bytes (from the verify side) can tell them apart
    let same_facts = || FakeParse::giving(stamp(5, 900, 2_000, 0));
    run(
        &FakeFetch::signed_bytes(1),
        &trust,
        &same_facts(),
        &mut keep,
    )
    .expect("first");
    assert_eq!(
        run(
            &FakeFetch::signed_bytes(2),
            &trust,
            &same_facts(),
            &mut keep
        ),
        Err("floor-mixed")
    );
    nothing_moved(&keep, Some(5));
    // the very same bytes again are the same catalog and are read again
    assert_eq!(
        run(
            &FakeFetch::signed_bytes(1),
            &trust,
            &same_facts(),
            &mut keep
        ),
        Ok(5)
    );
}

#[test]
fn a_newer_serial_issued_before_the_floor_is_backdated_and_refused() {
    let (fetch, trust) = (FakeFetch::signed(), FakeTrust::good());
    let mut keep = MemoryKeep::default();
    run(
        &fetch,
        &trust,
        &FakeParse::giving(stamp(5, 900, 2_000, 1)),
        &mut keep,
    )
    .expect("first");
    assert_eq!(
        run(
            &fetch,
            &trust,
            &FakeParse::giving(stamp(6, 100, 2_000, 2)),
            &mut keep
        ),
        Err("floor-backdated")
    );
    nothing_moved(&keep, Some(5));
}

#[test]
fn freeze_a_catalog_past_its_expiry_is_refused_even_on_a_first_read() {
    let (fetch, trust) = (FakeFetch::signed(), FakeTrust::good());
    let mut keep = MemoryKeep::default();
    assert_eq!(
        run(
            &fetch,
            &trust,
            &FakeParse::giving(stamp(5, 100, NOW - 1, 1)),
            &mut keep
        ),
        Err("floor-expired")
    );
    nothing_moved(&keep, None);
    assert_eq!(
        run(
            &fetch,
            &trust,
            &FakeParse::giving(stamp(5, 900, 800, 1)),
            &mut keep
        ),
        Err("floor-bad-validity")
    );
}

#[test]
fn a_stale_proof_cannot_lower_or_mix_the_floor_at_the_write() {
    let trust = FakeTrust::good();
    let mut keep = MemoryKeep::default();
    run(
        &FakeFetch::signed_bytes(1),
        &trust,
        &FakeParse::giving(stamp(5, 900, 2_000, 0)),
        &mut keep,
    )
    .expect("five");
    run(
        &FakeFetch::signed_bytes(2),
        &trust,
        &FakeParse::giving(stamp(6, 950, 2_000, 0)),
        &mut keep,
    )
    .expect("six");
    let (five, six) = (keep.proofs[0].clone(), keep.proofs[1].clone());
    // the proof of the older read comes late: the floor is checked again at the write and stays at six
    assert_eq!(
        keep.floors.advance(&five).map_err(FloorRefused::code),
        Err("floor-rollback")
    );
    assert_eq!(
        keep.floors.of(&id("ours")).map(|s| s.serial),
        Some(Serial(6))
    );
    assert_eq!(keep.floors.advance(&six), Ok(()));
}
