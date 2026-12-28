//! The `Parse` port over the package catalog format.
//!
//! Pattern: Adapter (the format crate's `parse` behind the `Parse` port).

use fs_format_package_catalog::{Catalog, CatalogLimits, ParseError, Schema, parse};
use fs_module_repository_signed::{Facts, Failed, Moment, Parse, Serial};

use crate::Refusal;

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
