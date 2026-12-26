//! `fs-module-repository-kinds`: what a repository kind is, as data, and the one registry of kinds.
//!
//! ONE object kind `repository` works alone (address, hosting, connection reference, keys, refresh, who may write, kind name). A KIND is
//! one registry ENTRY: its name, the allowed address types, the format that reads it, tree yes or no, refresh default, writable yes or
//! no, local server allowed yes or no, and the schemes it takes. The address has a closed type of two: a local path or an internet address; the check follows the
//! address type, never the kind. An entry that WIDENS trust is accepted only from a signed package of ours or from a source the person
//! accepted (writable, a local server, no signature needed, ANY local path, `ssh`). Not here: the object host and its records, the vault, the connection layer (they use these values).
//!
//! Pattern: Registry (one instance of `fs-core-registry`) over Specification values (the address check, the trust rule). Written with
//! AI help (Claude Sonnet 5.5), named openly. Interface status: draft.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod address;
mod entry;
mod file;
mod host;
mod internet;
mod kinds;
mod standard;

pub use address::{Address, AddressRefused, AddressType};
pub use entry::{EntryRefused, GENERAL, KindEntry, Provenance, Refresh, Trust};
pub use file::{FileRefused, MAX_BYTES, MAX_KINDS, parse_entries};
pub use host::HostClass;
pub use internet::Scheme;
pub use kinds::{AdmitRefused, KindRefused, KindRegistry};
pub use standard::standard_entries;
