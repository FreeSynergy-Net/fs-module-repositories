//! The refresh schedule: off, or every so many seconds.
//!
//! Pattern: Value object with a bound - an interval under 60 seconds is refused (a loop of network reads), `Off` is the default. Who may
//! set it (a person at their seat, never a bot or a run) is checked by the caller's door, not here. `due` answers whether a read is
//! owed at a moment and `next` moves the clock after a read, always forward.

use crate::stamp::Moment;

/// The least interval in seconds.
pub const MIN_INTERVAL: u32 = 60;

/// Why a schedule was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntervalTooShort;

/// The schedule of the automatic read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Schedule {
    /// No automatic read.
    #[default]
    Off,
    /// Every `seconds`; the next read is owed from `next` on.
    Every {
        /// The interval.
        seconds: u32,
        /// When the next read is owed.
        next: Moment,
    },
}

impl Schedule {
    /// Starts the schedule at `now`: the first read is owed after one interval.
    ///
    /// # Errors
    /// [`IntervalTooShort`] under [`MIN_INTERVAL`].
    pub fn every(seconds: u32, now: Moment) -> Result<Self, IntervalTooShort> {
        if seconds < MIN_INTERVAL {
            return Err(IntervalTooShort);
        }
        Ok(Self::Every {
            seconds,
            next: Moment(now.0.saturating_add(i64::from(seconds))),
        })
    }

    /// Whether a read is owed at `now`.
    #[must_use]
    pub fn due(self, now: Moment) -> bool {
        matches!(self, Self::Every { next, .. } if now >= next)
    }

    /// The schedule after a read at `now`: the next one is owed one interval later, never earlier than before.
    #[must_use]
    pub fn after_read(self, now: Moment) -> Self {
        match self {
            Self::Off => Self::Off,
            Self::Every { seconds, next } => {
                let later = Moment(now.0.saturating_add(i64::from(seconds)));
                Self::Every {
                    seconds,
                    next: if later > next { later } else { next },
                }
            }
        }
    }
}
