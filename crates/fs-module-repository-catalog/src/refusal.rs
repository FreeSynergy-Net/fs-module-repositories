//! The reason a catalog was not read.
//!
//! Pattern: Value object (a closed set of refusals, each with a stable code).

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
