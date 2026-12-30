//! `fs-module-repositories-rules`: the checks of the repositories module that are not data. The kinds are data in `sheet/commands.toml`;
//! the natives call these before any write. No storage, no host.
//!
//! Pattern: Specification (one small value type per rule, built only through its check) + State (the release state line).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod digest;
mod owner;
mod pin;
mod refusal;
mod source;
mod state;
mod tag;
mod version;

pub use digest::{Digest, check_commit};
pub use owner::check_owner;
pub use pin::PinTarget;
pub use refusal::Refusal;
pub use source::CrateSources;
pub use state::ReleaseState;
pub use tag::check_tag;
pub use version::check_version;
