//! Why a list was refused.
//!
//! Pattern: Value object (a closed set of reasons with stable codes; a refusal of the rules keeps its own code).

use fs_module_repositories_rules::Refusal;

/// Why a list was refused as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImportRefused {
    /// The text is larger than the bound.
    TooLarge,
    /// The text is not the expected TOML, or it has a key that is not known.
    Unreadable,
    /// A crate name is not in the crate-name grammar (a letter first, then letters, digits, `-` or `_`, at most 64).
    NameForm(String),
    /// A repository is not in the one form of its list.
    RepositoryForm(String),
    /// A crate is listed twice (the second line, by cargo name rules).
    Duplicate(String),
    /// A rule of the rules crate refused a line; its code stays.
    Rule(Refusal),
}

impl ImportRefused {
    /// The stable code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::TooLarge => "import-too-large",
            Self::Unreadable => "import-unreadable",
            Self::NameForm(_) => "import-name-form",
            Self::RepositoryForm(_) => "import-repository-form",
            Self::Duplicate(_) => "import-duplicate",
            Self::Rule(refusal) => refusal.code(),
        }
    }

    pub(crate) fn from_rule(refusal: Refusal, crate_name: &str) -> Self {
        match refusal {
            Refusal::CrateSourceTaken => Self::Duplicate(crate_name.to_owned()),
            other => Self::Rule(other),
        }
    }
}
