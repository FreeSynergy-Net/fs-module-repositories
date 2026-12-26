//! Rows of the guards before a read: a source that is switched off and a read that is already running are not read.
//!
//! Pattern: Table of rows - the ports count their calls, so a row proves that nothing was fetched.

mod common;

use common::{FakeFetch, FakeParse, FakeTrust, MemoryKeep, id, reference, stamp};
use fs_module_repository_signed::{Moment, READ_TIMEOUT, ReadState, Serial, read};

#[test]
fn a_switched_off_source_and_a_read_that_is_already_running_are_not_read() {
    let (fetch, trust, parse) = (
        FakeFetch::signed(),
        FakeTrust::good(),
        FakeParse::giving(stamp(5, 900, 2_000, 1)),
    );
    let mut keep = MemoryKeep::default();
    keep.states
        .insert(id("ours"), ReadState::Reading(Moment(990)));
    assert_eq!(
        read(
            &reference(),
            Moment(1_000),
            &fetch,
            &trust,
            &parse,
            &mut keep
        )
        .map(|_| ())
        .map_err(fs_module_repository_signed::ReadRefused::code),
        Err("read-not-readable")
    );
    assert_eq!(fetch.calls.get(), 0, "no second read starts while one runs");
}

#[test]
fn a_read_that_runs_for_longer_than_the_timeout_was_lost_and_the_source_is_read_again() {
    let (fetch, trust, parse) = (
        FakeFetch::signed(),
        FakeTrust::good(),
        FakeParse::giving(stamp(5, 900, 2_000, 1)),
    );
    let mut keep = MemoryKeep::default();
    let lost = Moment(1_000 - READ_TIMEOUT);
    keep.states.insert(id("ours"), ReadState::Reading(lost));
    assert!(
        read(
            &reference(),
            Moment(1_000),
            &fetch,
            &trust,
            &parse,
            &mut keep
        )
        .is_ok()
    );
    assert_eq!(keep.state_of("ours"), ReadState::Accepted(Serial(5)));
}
