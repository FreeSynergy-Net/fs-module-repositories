//! `fs-module-repository-signed`: the rules of reading a signed repository, with no network, no disk and no cryptography of its own.
//!
//! The rollback floor (`Floors`), the read state (`ReadState`), the accepted sources (`SourceList`), the refresh schedule (`Schedule`)
//! and the ONE verified read (`read`) over ports (`Fetch`, `Trust`, `Parse`, `Keep`). The verify primitive is the signing crate's, the
//! catalog format is the format crate's, the store is the host's; they plug into the ports. A kind's data (`fs-module-repository-kinds`)
//! decides which addresses a source may have.
//!
//! Pattern: Ports and adapters around a small domain (floor, state, list, schedule). Written with AI help (Claude Sonnet 5.5), named
//! openly. Interface status: draft.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod floor;
mod ports;
mod reading;
mod schedule;
mod source;
mod stamp;
mod state;

pub use floor::{Admitted, CLOCK_SKEW, FloorRefused, Floors};
pub use ports::{Failed, Fetch, Fetched, Keep, Parse, Trust};
pub use reading::{Verified, read};
pub use schedule::{IntervalTooShort, MIN_INTERVAL, Schedule};
pub use source::{Source, SourceId, SourceList, SourceRefused};
pub use stamp::{Digest, Facts, Moment, Serial, Stamp};
pub use state::{NotAllowed, READ_TIMEOUT, ReadRefused, ReadState};
