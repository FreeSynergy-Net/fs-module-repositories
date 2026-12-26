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
        }
    }
}

/// A catalog the floor admits: the only value `advance` takes.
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

    /// Whether `stamp` may be accepted from `source` at `now`; changes nothing.
    ///
    /// # Errors
    /// [`FloorRefused`] with the attack it is.
    pub fn admit(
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
        if let Some(floor) = self.floors.get(source) {
            if stamp.serial < floor.serial {
                return Err(FloorRefused::Rollback);
            }
            if stamp.serial == floor.serial && stamp.digest != floor.digest {
                return Err(FloorRefused::Mixed);
            }
            if stamp.serial > floor.serial && stamp.issued < floor.issued {
                return Err(FloorRefused::Backdated);
            }
        }
        Ok(Admitted {
            source: source.clone(),
            stamp,
        })
    }

    /// Moves the floor of the proof's source to the proof's catalog. The floor never goes down: a proof that is older than the floor
    /// (made before another read advanced it) leaves the floor where it is.
    pub fn advance(&mut self, proof: &Admitted) {
        let newer = self
            .floors
            .get(&proof.source)
            .is_none_or(|floor| proof.stamp.serial >= floor.serial);
        if newer {
            self.floors.insert(proof.source.clone(), proof.stamp);
        }
    }
}
