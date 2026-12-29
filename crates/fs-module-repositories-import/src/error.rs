//! Why a list was refused.
//!
//! Pattern: Value object (a closed set of reasons with stable codes).

use fs_module_repositories_rules::Refusal;

/// Why a list was refused as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImportRefused {
    /// The text is not the expected TOML.
    Unreadable,
    /// A line has an empty crate name or an empty repository.
    EmptyField,
    /// A crate is listed twice (the second line, by cargo name rules).
    Duplicate(String),
}

impl ImportRefused {
    /// The stable code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Unreadable => "import-unreadable",
            Self::EmptyField => "import-empty-field",
            Self::Duplicate(_) => "import-duplicate",
        }
    }

    pub(crate) fn from_rule(refusal: Refusal, crate_name: &str) -> Self {
        match refusal {
            Refusal::CrateSourceTaken => Self::Duplicate(crate_name.to_owned()),
            _ => Self::EmptyField,
        }
    }
}
