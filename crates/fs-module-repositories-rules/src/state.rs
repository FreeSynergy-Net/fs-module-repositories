//! The release state line.
//!
//! Pattern: State (an ordered line of states that only moves forward).

use crate::Refusal;

/// The state of a release: draft, signed, published, yanked. It only moves forward, one step or more; a yank is a state, never a delete.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReleaseState {
    /// Being prepared; every field may change.
    Draft,
    /// Signed; waiting to be published.
    Signed,
    /// Published; its fields are fixed.
    Published,
    /// Withdrawn after publishing; its fields stay fixed.
    Yanked,
}

impl ReleaseState {
    /// The state word of the sheet.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Signed => "signed",
            Self::Published => "published",
            Self::Yanked => "yanked",
        }
    }

    /// The state of a sheet word, or none.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        [Self::Draft, Self::Signed, Self::Published, Self::Yanked]
            .into_iter()
            .find(|state| state.word() == word)
    }

    /// Whether the release's fields are fixed (published or yanked).
    #[must_use]
    pub const fn is_fixed(self) -> bool {
        matches!(self, Self::Published | Self::Yanked)
    }

    /// The move from `self` to `next`: only to the very next state (draft, signed, published, yanked); no step is skipped, none repeated, none taken back.
    ///
    /// # Errors
    /// `StateBackward` when `next` is not after `self`, `StateSkipped` when it is later than the very next state.
    pub fn advance(self, next: Self) -> Result<Self, Refusal> {
        let following = match self {
            Self::Draft => Some(Self::Signed),
            Self::Signed => Some(Self::Published),
            Self::Published => Some(Self::Yanked),
            Self::Yanked => None,
        };
        if next <= self {
            Err(Refusal::StateBackward)
        } else if following == Some(next) {
            Ok(next)
        } else {
            Err(Refusal::StateSkipped)
        }
    }

    /// Whether a field of the release may change while it is in this state (a fixed release refuses every field write; only `advance` may act).
    ///
    /// # Errors
    /// `ReleaseFixed` when the release is published or yanked.
    pub const fn may_edit_fields(self) -> Result<(), Refusal> {
        if self.is_fixed() {
            Err(Refusal::ReleaseFixed)
        } else {
            Ok(())
        }
    }
}
