//! The file form of kind entries: TOML a signed package of ours can carry.
//!
//! Pattern: Parse, don't validate - the text becomes plain `KindEntry` values through the same checks as a hand-built entry (spelled
//! name, at least one address type, schemes, format name, refresh bound); an unknown key, an unknown word or a wrong type refuses the
//! WHOLE file, so a half-read file never reaches the registry. The file holds NO provenance: that is decided by the caller from the
//! signature it checked. Keys are kebab-case, one `[[kind]]` table per entry:
//!
//! ```toml
//! [[kind]]
//! name = "holiday-list"
//! address-types = ["internet-address"]   # local-path | internet-address
//! schemes = ["https"]                    # https | ssh; default ["https"]
//! format = "holiday-list"                # optional: absent = the person picks it
//! tree = false                           # default false
//! refresh = 604800                       # "manual" (default) or seconds, at least 60
//! writable = false                       # default false
//! local-server-allowed = false           # default false
//! signature-required = true              # default true
//! ```

use serde::Deserialize;

use crate::address::AddressType;
use crate::entry::{EntryRefused, KindEntry, Refresh};
use crate::internet::Scheme;

/// The most bytes of a file of entries (checked before the text is parsed).
pub const MAX_BYTES: usize = 64 * 1024;
/// The most entries of a file (checked on the text before the parse and on the parsed table).
pub const MAX_KINDS: usize = 256;

/// Why a file of entries was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileRefused {
    /// The text is no TOML of this shape (also an unknown key or a wrong type).
    Syntax,
    /// An address type word that is not `local-path` or `internet-address`.
    AddressType,
    /// A scheme word that is not `https` or `ssh`.
    Scheme,
    /// A refresh that is neither `"manual"` nor a number of seconds.
    RefreshWord,
    /// An entry broke its own rule (the first field is the place of the entry in the file, from 0; the text of the file is never echoed).
    Entry(usize, EntryRefused),
    /// The text is longer than [`MAX_BYTES`] or holds more than [`MAX_KINDS`] entries.
    TooLarge,
    /// Two entries have the same name (the second one's place in the file, from 0).
    Duplicate(usize),
}

impl FileRefused {
    /// The stable code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Syntax => "kind-file-syntax",
            Self::AddressType => "kind-file-address-type",
            Self::Scheme => "kind-file-scheme",
            Self::RefreshWord => "kind-file-refresh",
            Self::Entry(..) => "kind-file-entry",
            Self::TooLarge => "kind-file-too-large",
            Self::Duplicate(_) => "kind-file-duplicate",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    kind: Vec<Row>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RefreshValue {
    Word(String),
    Seconds(u32),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct Row {
    name: String,
    address_types: Vec<String>,
    schemes: Option<Vec<String>>,
    format: Option<String>,
    #[serde(default)]
    tree: bool,
    refresh: Option<RefreshValue>,
    #[serde(default)]
    writable: bool,
    #[serde(default)]
    local_server_allowed: bool,
    signature_required: Option<bool>,
}

fn entry(place: usize, row: Row) -> Result<KindEntry, FileRefused> {
    let types = row
        .address_types
        .iter()
        .map(|word| AddressType::from_word(word).ok_or(FileRefused::AddressType))
        .collect::<Result<Vec<_>, _>>()?;
    let named = |e| FileRefused::Entry(place, e);
    let mut built = KindEntry::new(&row.name, &types, row.format.as_deref()).map_err(named)?;
    if let Some(words) = &row.schemes {
        let schemes = words
            .iter()
            .map(|word| Scheme::from_word(word).ok_or(FileRefused::Scheme))
            .collect::<Result<Vec<_>, _>>()?;
        built = built.with_schemes(&schemes).map_err(named)?;
    }
    let refresh = match row.refresh {
        None => Refresh::Manual,
        Some(RefreshValue::Word(word)) if word == "manual" => Refresh::Manual,
        Some(RefreshValue::Word(_)) => return Err(FileRefused::RefreshWord),
        Some(RefreshValue::Seconds(seconds)) => Refresh::Every(seconds),
    };
    built = built.with_refresh(refresh).map_err(named)?;
    built.tree = row.tree;
    built.trust.writable = row.writable;
    built.trust.local_server_allowed = row.local_server_allowed;
    built.trust.signature_required = row.signature_required.unwrap_or(true);
    Ok(built)
}

/// The entries of a file, in file order.
///
/// # Errors
/// [`FileRefused`]: the whole file is refused at the first problem (too long, bad TOML, unknown key or word, a broken entry, a name
/// twice); nothing is returned. Hand the entries to `KindRegistry::contribute_all`, which is all or nothing too.
pub fn parse_entries(text: &str) -> Result<Vec<KindEntry>, FileRefused> {
    if text.len() > MAX_BYTES || text.matches("[[kind]]").count() > MAX_KINDS {
        return Err(FileRefused::TooLarge);
    }
    let file: File = toml::from_str(text).map_err(|_| FileRefused::Syntax)?;
    if file.kind.len() > MAX_KINDS {
        return Err(FileRefused::TooLarge);
    }
    let mut entries: Vec<KindEntry> = Vec::with_capacity(file.kind.len());
    for (place, row) in file.kind.into_iter().enumerate() {
        let built = entry(place, row)?;
        if entries.iter().any(|seen| seen.name() == built.name()) {
            return Err(FileRefused::Duplicate(place));
        }
        entries.push(built);
    }
    Ok(entries)
}
