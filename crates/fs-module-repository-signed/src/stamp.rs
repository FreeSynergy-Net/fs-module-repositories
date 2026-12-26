//! The facts of one signed catalog that the floor compares: serial, time of issue, time of expiry and digest.
//!
//! Pattern: Value objects - small checked newtypes. The FORMAT reads the serial, the issue time and the expiry out of the catalog
//! (`Facts`); the DIGEST of the signed bytes is NEVER the format's word: it comes from the verify side (the signing crate computes
//! SHA-256 over the bytes it verified), so a lying or buggy parse cannot make two different signed catalogs look the same. A `Stamp`
//! is the two together, made only by the read flow.

use crate::ports::Failed;

/// The serial of a catalog: it only goes up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Serial(pub u64);

/// A moment, in seconds since 1970 (UTC). A stand-in for the time type of the core until `fs-core-time` carries it (card).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Moment(pub i64);

/// The digest of the signed bytes of a catalog (SHA-256, 32 bytes), given by the verify side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Digest(pub [u8; 32]);

/// What the format reads out of a catalog: the serial, when it was issued and when it expires. Required: a catalog that does not say
/// when it expires cannot be refused as frozen, so it is not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    /// The serial.
    pub serial: Serial,
    /// When it was issued.
    pub issued: Moment,
    /// After this moment it is not read any more (a stale mirror cannot freeze the clients).
    pub expires: Moment,
}

impl Facts {
    /// The facts of a format whose expiry is optional: no expiry is refused.
    ///
    /// # Errors
    /// [`Failed`] when the catalog has no expiry.
    pub const fn from_optional(
        serial: Serial,
        issued: Moment,
        expires: Option<Moment>,
    ) -> Result<Self, Failed> {
        match expires {
            Some(expires) => Ok(Self {
                serial,
                issued,
                expires,
            }),
            None => Err(Failed),
        }
    }
}

/// The facts of a catalog together with the digest of its signed bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    /// The serial.
    pub serial: Serial,
    /// When it was issued.
    pub issued: Moment,
    /// When it expires.
    pub expires: Moment,
    /// The digest of the signed bytes.
    pub digest: Digest,
}

impl Stamp {
    pub(crate) const fn of(facts: Facts, digest: Digest) -> Self {
        Self {
            serial: facts.serial,
            issued: facts.issued,
            expires: facts.expires,
            digest,
        }
    }
}
