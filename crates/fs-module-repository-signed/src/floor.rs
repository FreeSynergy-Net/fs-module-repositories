//! The rollback floor of a source: the newest catalog that was ever accepted, and the rule that only a newer one is accepted next.
//!
//! Pattern: State + Specification - `Floors` holds one floor per source and has NO setter: a floor moves only through `admit`, which
//! answers an `Admitted` proof, and `advance`, which takes that proof. The named attacks are refused with their own reason: ROLLBACK
//! (an older serial), MIXED (the same serial with another digest), BACKDATED (a newer serial issued earlier than the floor), FREEZE
//! (a catalog past its expiry). A first read has no floor and is admitted. The floor is module data, never a generic record: no
//! update word reaches it.

use std::collections::BTreeMap;

use crate::source::SourceId;
use crate::stamp::{Moment, Stamp};

/// Why a catalog is not admitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FloorRefused {
    /// The serial is lower than the floor (rollback).
    Rollback,
    /// The serial is the floor's but the digest is another (mix-and-match).
    Mixed,
    /// A higher serial that was issued before the floor's catalog.
    Backdated,
    /// The catalog is past its expiry (freeze).
    Expired,
    /// The catalog expires before it was issued.
    BadValidity,
    /// The catalog was issued after `now` plus the allowed clock skew (a future issue time would make every later catalog backdated).
    FutureIssue,
}

impl FloorRefused {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Rollback => "floor-rollback",
            Self::Mixed => "floor-mixed",
            Self::Backdated => "floor-backdated",
            Self::Expired => "floor-expired",
            Self::BadValidity => "floor-bad-validity",
            Self::FutureIssue => "floor-future-issue",
        }
    }
}

/// The most seconds a catalog may be issued ahead of the clock.
pub const CLOCK_SKEW: i64 = 300;

/// A catalog the floor admits: the only value `advance` takes. Only the read flow makes one: no field is public and the method that
/// makes one is private to the crate, so no caller can push a floor to a serial no real catalog reaches.
///
/// ```compile_fail,E0451
/// fn forge(source: fs_module_repository_signed::SourceId, stamp: fs_module_repository_signed::Stamp) -> fs_module_repository_signed::Admitted {
///     fs_module_repository_signed::Admitted { source, stamp }
/// }
/// ```
///
/// ```compile_fail,E0624
/// fn push(floors: &fs_module_repository_signed::Floors, source: &fs_module_repository_signed::SourceId, stamp: fs_module_repository_signed::Stamp) {
///     let _ = floors.admit(source, stamp, fs_module_repository_signed::Moment(0));
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Admitted {
    source: SourceId,
    stamp: Stamp,
}

impl Admitted {
    /// The facts of the admitted catalog.
    #[must_use]
    pub const fn stamp(&self) -> Stamp {
        self.stamp
    }

    /// The source it came from.
    #[must_use]
    pub const fn source(&self) -> &SourceId {
        &self.source
    }
}

/// The floors of all sources.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Floors {
    floors: BTreeMap<SourceId, Stamp>,
}

impl Floors {
    /// No floor yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The floor of a source: the stamp of the newest catalog accepted from it.
    #[must_use]
    pub fn of(&self, source: &SourceId) -> Option<Stamp> {
        self.floors.get(source).copied()
    }

    /// Whether `stamp` would be accepted from `source` at `now`; changes nothing. Only the read flow makes the `Admitted` proof that
    /// moves a floor, so no caller can push a floor to a serial no real catalog reaches.
    ///
    /// # Errors
    /// [`FloorRefused`] with the attack it is.
    pub fn check(&self, source: &SourceId, stamp: Stamp, now: Moment) -> Result<(), FloorRefused> {
        self.admit(source, stamp, now).map(|_| ())
    }

    pub(crate) fn admit(
        &self,
        source: &SourceId,
        stamp: Stamp,
        now: Moment,
    ) -> Result<Admitted, FloorRefused> {
        if stamp.expires < stamp.issued {
            return Err(FloorRefused::BadValidity);
        }
        if now > stamp.expires {
            return Err(FloorRefused::Expired);
        }
        if stamp.issued.0 > now.0.saturating_add(CLOCK_SKEW) {
            return Err(FloorRefused::FutureIssue);
        }
        self.against_floor(source, stamp)?;
        Ok(Admitted {
            source: source.clone(),
            stamp,
        })
    }

    fn against_floor(&self, source: &SourceId, stamp: Stamp) -> Result<(), FloorRefused> {
        let Some(floor) = self.floors.get(source) else {
            return Ok(());
        };
        if stamp.serial < floor.serial {
            return Err(FloorRefused::Rollback);
        }
        if stamp.serial == floor.serial && stamp.digest != floor.digest {
            return Err(FloorRefused::Mixed);
        }
        if stamp.serial > floor.serial && stamp.issued < floor.issued {
            return Err(FloorRefused::Backdated);
        }
        Ok(())
    }

    /// Moves the floor of the proof's source to the proof's catalog. The same rules as the check are applied AGAIN against the floor as it
    /// is now (another read may have moved it since): a proof that is stale, mixed or backdated now is refused and the floor stays. A
    /// store adapter moves a floor only through this method.
    ///
    /// # Errors
    /// [`FloorRefused`] when the proof no longer fits the floor.
    pub fn advance(&mut self, proof: &Admitted) -> Result<(), FloorRefused> {
        self.against_floor(&proof.source, proof.stamp)?;
        self.floors.insert(proof.source.clone(), proof.stamp);
        Ok(())
    }
}
