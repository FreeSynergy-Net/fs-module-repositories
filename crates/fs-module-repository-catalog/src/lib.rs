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

use fs_format_package_catalog::{Catalog, CatalogLimits, ParseError, Schema, parse};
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

/// Why a catalog was not read: a code for the audit and the rows, never an echo of the input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refusal {
    /// The bytes are no catalog of the format.
    NotACatalog,
    /// The schema is not one of the allowed list (2 and 3): a schema 1 catalog has no freshness, a later one is unknown.
    SchemaUnsupported,
    /// The serial, the issue time or the expiry is missing, or the expiry is not after the issue (whole seconds).
    FreshnessMissing,
}

impl Refusal {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotACatalog => "not-a-catalog",
            Self::SchemaUnsupported => "schema-unsupported",
            Self::FreshnessMissing => "freshness-missing",
        }
    }
}

impl SchemaTwoParse {
    /// Reads the verified bytes with the reason of a refusal.
    ///
    /// # Errors
    /// [`Refusal`].
    pub fn read(&self, bytes: &[u8]) -> Result<(Catalog, Facts), Refusal> {
        let catalog = parse(bytes, &self.limits).map_err(|error| match error {
            // a schema number the format does not know is a schema refusal, not a broken file
            ParseError::UnknownSchema { .. } => Refusal::SchemaUnsupported,
            _ => Refusal::NotACatalog,
        })?;
        // a positive list: a schema that is added later is not read until it is named here
        if !matches!(catalog.head.schema, Schema::Two | Schema::Three) {
            return Err(Refusal::SchemaUnsupported);
        }
        let (issued, expires) = catalog.head.freshness().ok_or(Refusal::FreshnessMissing)?;
        let (issued, expires) = (seconds(issued.millis()), seconds(expires.millis()));
        // whole seconds can make the two equal: such a catalog never lives
        if expires <= issued {
            return Err(Refusal::FreshnessMissing);
        }
        let facts = Facts::from_optional(
            Serial(catalog.head.serial.get()),
            Moment(issued),
            Some(Moment(expires)),
        )
        .map_err(|_| Refusal::FreshnessMissing)?;
        Ok((catalog, facts))
    }
}

impl Parse for SchemaTwoParse {
    type Catalog = Catalog;

    fn parse(&self, bytes: &[u8]) -> Result<(Catalog, Facts), Failed> {
        self.read(bytes).map_err(|_| Failed)
    }
}

#[cfg(test)]
mod tests;
