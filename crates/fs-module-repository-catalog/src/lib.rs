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

use fs_format_package_catalog::{Catalog, CatalogLimits, Schema, parse};
use fs_module_repository_signed::{Facts, Failed, Moment, Parse, Serial};

/// The parse of a signed catalog of schema 2 or 3.
#[derive(Debug, Default)]
pub struct SchemaTwoParse {
    limits: CatalogLimits,
}

impl SchemaTwoParse {
    /// The parse with the limits of the format.
    #[must_use]
    pub fn new(limits: CatalogLimits) -> Self {
        Self { limits }
    }
}

/// Whole seconds of an instant held in milliseconds (the floor counts seconds); a millisecond part is dropped towards the past.
fn seconds(millis: i64) -> i64 {
    millis.div_euclid(1000)
}

impl Parse for SchemaTwoParse {
    type Catalog = Catalog;

    fn parse(&self, bytes: &[u8]) -> Result<(Catalog, Facts), Failed> {
        let catalog = parse(bytes, &self.limits).map_err(|_| Failed)?;
        if catalog.head.schema == Schema::One {
            return Err(Failed);
        }
        let (issued, expires) = catalog.head.freshness().ok_or(Failed)?;
        let facts = Facts::from_optional(
            Serial(catalog.head.serial.get()),
            Moment(seconds(issued.millis())),
            Some(Moment(seconds(expires.millis()))),
        )?;
        Ok((catalog, facts))
    }
}

#[cfg(test)]
mod tests;
