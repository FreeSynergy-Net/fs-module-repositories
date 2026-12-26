//! The facts of one signed catalog that the floor compares: serial, time of issue, time of expiry and digest.
//!
//! Pattern: Value objects - small checked newtypes; a `Stamp` is made by the format that parsed the catalog (the parse port), never by
//! the caller of a read. The digest is the SHA-256 of the signed bytes, computed by the verify side and handed in as 32 bytes.

/// The serial of a catalog: it only goes up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Serial(pub u64);

/// A moment, in seconds since 1970 (UTC). A stand-in for the time type of the core until `fs-core-time` carries it (card).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Moment(pub i64);

/// The digest of the signed bytes of a catalog (32 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Digest(pub [u8; 32]);

/// What a verified, parsed catalog says about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    /// The serial.
    pub serial: Serial,
    /// When it was issued.
    pub issued: Moment,
    /// After this moment it is not read any more (a stale mirror cannot freeze the clients).
    pub expires: Moment,
    /// The digest of the signed bytes.
    pub digest: Digest,
}
