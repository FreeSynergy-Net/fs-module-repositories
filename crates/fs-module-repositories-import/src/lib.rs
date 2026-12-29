//! `fs-module-repositories-import`: the two lists of the old tool as values for the kinds of the repositories module.
//! Pure parsing and checking; no storage, no host.
//!
//! Pattern: Adapter (the old list format on one side, the values of the new kinds on the other).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod error;
mod owners;
mod shape;
mod sources;

pub use error::ImportRefused;
pub use owners::{PinnedOwner, read_pinned_owners};
pub use shape::MAX_BYTES;
pub use sources::{SourceLine, read_crate_sources};
