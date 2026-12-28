//! `fs-module-repository-catalog`: the `Parse` port of the signed read over the package catalog format.
//!
//! Only catalogs of schema 2 and 3 are read: they REQUIRE `fs-serial`, `fs-issued` and `fs-expires` (the format refuses a file that lacks
//! one or whose expiry is not after the issue), so the floor can refuse a frozen or rolled-back catalog. A schema 1 catalog has no such
//! protection and is refused here (`Failed`), never read as "serial 0, never expires". The digest is NOT taken from the format: it comes
//! from the verify side. The adapter reads no clock and judges nothing; the floor and the read flow do.
//!
//! Pattern: Adapter (the format crate's `parse` behind the `Parse` port). Written with AI help (Claude Sonnet 5.5), named openly.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod parse;
mod refusal;

pub use parse::SchemaTwoParse;
pub use refusal::Refusal;

#[cfg(test)]
mod tests;
