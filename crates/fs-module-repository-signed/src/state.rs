//! The read state of a source: what the last read of it was.
//!
//! Pattern: State machine - `NeverRead`, `Reading`, `Accepted`, `Refused`. A read begins from any state but a RECENT `Reading` (one read
//! at a time per source; a read older than the timeout was lost with its process and is replaced); it ends accepted or refused, and only from `Reading`: nothing is accepted that was not read. The state is module data
//! next to the floor, never a generic record.

use crate::floor::FloorRefused;
use crate::stamp::{Moment, Serial};

/// Why a read was refused (the first problem of the one flow).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReadRefused {
    /// The source is switched off or unknown.
    NotReadable,
    /// The bytes could not be fetched.
    Fetch,
    /// There is no signature, or it does not verify with the pinned keys.
    Signature,
    /// The signed bytes are no catalog the format reads.
    Parse,
    /// The floor does not admit the catalog (the attack is inside).
    Floor(FloorRefused),
    /// The result could not be kept; nothing changed.
    Keep,
    /// A read was running when the process ended (found at start, or older than [`READ_TIMEOUT`]).
    Interrupted,
}

impl ReadRefused {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotReadable => "read-not-readable",
            Self::Fetch => "read-fetch",
            Self::Signature => "read-signature",
            Self::Parse => "read-parse",
            Self::Floor(inner) => inner.code(),
            Self::Keep => "read-keep",
            Self::Interrupted => "read-interrupted",
        }
    }
}

/// The seconds after which a running read counts as lost (the process ended or hangs) and another may begin. It is the UPPER BOUND of
/// one read: the time bound of the `Fetch` adapter and of the whole flow stays below it.
pub const READ_TIMEOUT: i64 = 600;

/// What the last read of a source was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadState {
    /// Never read.
    NeverRead,
    /// A read is running since this moment.
    Reading(Moment),
    /// The last read was accepted (the serial it accepted).
    Accepted(Serial),
    /// The last read was refused.
    Refused(ReadRefused),
}

/// A move the state does not allow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAllowed;

impl ReadState {
    /// Begins a read at `now`. A read that runs for less than [`READ_TIMEOUT`] blocks another one; an older running read is lost
    /// (the process ended in the middle) and is replaced.
    ///
    /// # Errors
    /// [`NotAllowed`] while a recent read is running.
    pub fn begin(self, now: Moment) -> Result<Self, NotAllowed> {
        match self {
            Self::Reading(since) if now.0.saturating_sub(since.0) < READ_TIMEOUT => Err(NotAllowed),
            _ => Ok(Self::Reading(now)),
        }
    }

    /// The state found at the start of the process: a read that was running is over, it was interrupted.
    #[must_use]
    pub const fn recover(self) -> Self {
        match self {
            Self::Reading(_) => Self::Refused(ReadRefused::Interrupted),
            other => other,
        }
    }

    /// Ends a running read as accepted.
    ///
    /// # Errors
    /// [`NotAllowed`] when no read is running.
    pub const fn accept(self, serial: Serial) -> Result<Self, NotAllowed> {
        match self {
            Self::Reading(_) => Ok(Self::Accepted(serial)),
            _ => Err(NotAllowed),
        }
    }

    /// Ends a running read as refused.
    ///
    /// # Errors
    /// [`NotAllowed`] when no read is running.
    pub const fn refuse(self, why: ReadRefused) -> Result<Self, NotAllowed> {
        match self {
            Self::Reading(_) => Ok(Self::Refused(why)),
            _ => Err(NotAllowed),
        }
    }
}
