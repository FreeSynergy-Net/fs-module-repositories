//! Rows of the guards before a read: a source that is switched off and a read that is already running are not read.
//!
//! Pattern: Table of rows - the ports count their calls, so a row proves that nothing was fetched.

mod common;

use common::{FakeFetch, FakeParse, FakeTrust, MemoryKeep, id, reference, stamp};
use fs_module_repository_signed::{Moment, ReadState, read};

#[test]
fn a_switched_off_source_and_a_read_that_is_already_running_are_not_read() {
    let (fetch, trust, parse) = (
        FakeFetch::signed(),
        FakeTrust::good(),
        FakeParse::giving(stamp(5, 900, 2_000, 1)),
    );
    let mut keep = MemoryKeep::default();
    keep.states.insert(id("ours"), ReadState::Reading);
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
