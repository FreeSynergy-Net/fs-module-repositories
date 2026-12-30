//! `fs-module-repositories-natives`: the words of the repositories module that write its records through the object host. The kinds,
//! fields and texts are data in `sheet/commands.toml`; the checks are in `fs-module-repositories-rules`.
//!
//! Pattern: Capability (the module key of the host) over the rules crate; one word per file (release, advance, records).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod advance;
mod facts;
mod gate;
mod records;
mod release;

pub use advance::{TagGate, advance_release};
pub use facts::{
    CODE, FROZEN, LOOSENS_TEST, ONLY_CHECKLIST, ONLY_DOCS, ONLY_FORMAT, ONLY_PINS, Observed,
    SECURITY_LISTED, TAG_ASKED, TOUCHES_GATE, facts_of,
};
pub use gate::DecisionGate;
pub use records::{create_asset, create_crate_owner, create_crate_source, create_pin};
pub use release::{CreateFault, create_release};

/// The name of the module: the prefix of its kinds in the host and the key of its sheet.
pub const MODULE: &str = "repositories";

/// The kinds of the module sheet, by their sheet keys.
pub const KINDS: [&str; 5] = [
    "releases",
    "release-assets",
    "pins",
    "crate-sources",
    "crate-owners",
];
