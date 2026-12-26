//! The read state of a source: what the last read of it was.
//!
//! Pattern: State machine - `NeverRead`, `Reading`, `Accepted`, `Refused`. A read begins from any state but `Reading` (one read at a time
//! per source); it ends accepted or refused, and only from `Reading`: nothing is accepted that was not read. The state is module data
//! next to the floor, never a generic record.

use crate::floor::FloorRefused;
use crate::stamp::Serial;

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
        }
    }
}

/// What the last read of a source was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadState {
    /// Never read.
    NeverRead,
    /// A read is running.
    Reading,
    /// The last read was accepted (the serial it accepted).
    Accepted(Serial),
    /// The last read was refused.
    Refused(ReadRefused),
}

/// A move the state does not allow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAllowed;

impl ReadState {
    /// Begins a read.
    ///
    /// # Errors
    /// [`NotAllowed`] while a read is already running.
    pub const fn begin(self) -> Result<Self, NotAllowed> {
        match self {
            Self::Reading => Err(NotAllowed),
            _ => Ok(Self::Reading),
        }
    }

    /// Ends a running read as accepted.
    ///
    /// # Errors
    /// [`NotAllowed`] when no read is running.
    pub const fn accept(self, serial: Serial) -> Result<Self, NotAllowed> {
        match self {
            Self::Reading => Ok(Self::Accepted(serial)),
            _ => Err(NotAllowed),
        }
    }

    /// Ends a running read as refused.
    ///
    /// # Errors
    /// [`NotAllowed`] when no read is running.
    pub const fn refuse(self, why: ReadRefused) -> Result<Self, NotAllowed> {
        match self {
            Self::Reading => Ok(Self::Refused(why)),
            _ => Err(NotAllowed),
        }
    }
}
