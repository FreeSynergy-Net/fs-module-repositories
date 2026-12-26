//! The ports of a read: what the flow needs from the outside, one trait each, so every attack has a fake.
//!
//! Pattern: Ports and adapters - `Fetch` brings the bytes, `Trust` verifies the signature with the pinned keys of the source (the
//! signing crate of the door implements it), `Parse` is the format of the catalog (the format crate), `Keep` is the store of the floors,
//! the read states and the kept catalogs. The flow in `reading` is the only caller; none of them is told what the others answered.

use fs_module_repository_kinds::Address;

use crate::floor::Admitted;
use crate::source::SourceId;
use crate::stamp::{Digest, Facts};
use crate::state::ReadState;

/// A port could not do what it was asked (the reason stays with the adapter; the flow only needs to know that it failed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failed;

/// The signed bytes of a catalog and its detached signature (empty when there is none).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fetched {
    /// The catalog.
    pub bytes: Vec<u8>,
    /// The detached signature.
    pub signature: Vec<u8>,
}

/// Brings the signed bytes of a source.
pub trait Fetch {
    /// The bytes and the signature of the source at its address.
    ///
    /// # Errors
    /// [`Failed`] when nothing could be fetched.
    fn fetch(&self, source: &SourceId, address: &Address) -> Result<Fetched, Failed>;
}

/// Verifies a detached signature with the pinned keys of a source.
pub trait Trust {
    /// Verifies `signature` over `bytes` for `source` and answers the SHA-256 digest of EXACTLY the bytes that were verified (the verify
    /// side computes it from the same buffer it checked, never from a second read; the format is never asked for the digest).
    ///
    /// # Errors
    /// [`Failed`] for no signature, a bad signature or a key that is not pinned for the source.
    fn verify(&self, source: &SourceId, bytes: &[u8], signature: &[u8]) -> Result<Digest, Failed>;
}

/// The format of the catalog.
pub trait Parse {
    /// What a parsed catalog is (offers and declarations).
    type Catalog;

    /// Reads VERIFIED bytes: the catalog and its facts (serial, issue time and a REQUIRED expiry; a format whose expiry is optional uses
    /// `Facts::from_optional`, which refuses a catalog without one).
    ///
    /// # Errors
    /// [`Failed`] when the bytes are no catalog of the format.
    fn parse(&self, bytes: &[u8]) -> Result<(Self::Catalog, Facts), Failed>;
}

/// The store of what a read leaves behind. The floor and the state are written together with the catalog, last.
pub trait Keep<C> {
    /// The state of a source.
    fn state(&self, source: &SourceId) -> ReadState;

    /// The floors as they are now.
    fn floors(&self) -> &crate::floor::Floors;

    /// Writes the state of a source (a read begins or is refused).
    ///
    /// # Errors
    /// [`Failed`] when it cannot be written.
    fn set_state(&mut self, source: &SourceId, state: ReadState) -> Result<(), Failed>;

    /// Keeps the catalog, moves the floor by the proof (the adapter MUST use `Floors::advance`, which checks the proof against the floor
    /// again at the write) and sets the state, all or nothing.
    ///
    /// # Errors
    /// [`Failed`] when it cannot be written; nothing changed.
    fn commit(&mut self, proof: &Admitted, catalog: C, state: ReadState) -> Result<(), Failed>;
}
