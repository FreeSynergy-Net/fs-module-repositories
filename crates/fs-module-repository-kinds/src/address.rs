//! The address of a repository: a closed type of two, each checked its own way.
//!
//! Pattern: Value object over a closed enum - a checked `Address` exists only through `Address::parse`; the type is fixed by the data
//! of the record, the check follows the type (never the kind). A LOCAL PATH is absolute, has no `..` segment and no control character;
//! the path format of the OS family and the open by handle are the OS part's business (card: a typed name from the format crate).
//! An INTERNET ADDRESS has an allowed scheme (`https` or `ssh`), a host, an optional port, no password and, for `https`, no user part.

use crate::host::HostClass;
use crate::internet::{Scheme, canonical_internet, check_internet};

/// The most characters of an address.
pub const ADDRESS_MAX: usize = 2048;

/// The two kinds of address (closed: a third one is a decision of the user, not an entry).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AddressType {
    /// A path on this machine.
    LocalPath,
    /// An address on the internet.
    InternetAddress,
}

impl AddressType {
    /// Both types.
    pub const ALL: [Self; 2] = [Self::LocalPath, Self::InternetAddress];

    /// The stable word in data.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::LocalPath => "local-path",
            Self::InternetAddress => "internet-address",
        }
    }

    /// The type of a word, or `None`.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|ty| ty.word() == word)
    }
}

/// Why an address was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AddressRefused {
    /// Empty.
    Empty,
    /// Longer than [`ADDRESS_MAX`].
    TooLong,
    /// A control character, a space or a NUL.
    BadCharacter,
    /// A local path that is not absolute.
    NotAbsolute,
    /// A local path with a `..` segment.
    ParentSegment,
    /// A local path that is a NETWORK or device path (`\\host\share`, `//host/share`, `\\?\`, `\\.\`): not a place on this machine.
    NetworkPath,
    /// An internet address whose scheme is not on the list.
    Scheme,
    /// No host, or a host that is no name or address literal.
    Host,
    /// A port that is not a number up to 65535.
    Port,
    /// A password in the address, or a user part on a scheme that has none.
    Credentials,
    /// A fragment (`#...`): it is no part of the place, and the connection's endpoint refuses it.
    Fragment,
}

impl AddressRefused {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Empty => "address-empty",
            Self::TooLong => "address-too-long",
            Self::BadCharacter => "address-bad-character",
            Self::NotAbsolute => "address-not-absolute",
            Self::ParentSegment => "address-parent-segment",
            Self::NetworkPath => "address-network-path",
            Self::Scheme => "address-scheme",
            Self::Host => "address-host",
            Self::Port => "address-port",
            Self::Credentials => "address-credentials",
            Self::Fragment => "address-fragment",
        }
    }
}

/// A checked address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    ty: AddressType,
    text: String,
    host: Option<HostClass>,
    scheme: Option<Scheme>,
}

impl Address {
    /// Checks `text` as an address of type `ty`.
    ///
    /// # Errors
    /// [`AddressRefused`] for the first rule it breaks.
    pub fn parse(ty: AddressType, text: &str) -> Result<Self, AddressRefused> {
        if text.is_empty() {
            return Err(AddressRefused::Empty);
        }
        if text.len() > ADDRESS_MAX {
            return Err(AddressRefused::TooLong);
        }
        if text.chars().any(|c| c.is_control() || c == ' ') {
            return Err(AddressRefused::BadCharacter);
        }
        let (host, scheme, text) = match ty {
            AddressType::LocalPath => {
                check_local_path(text)?;
                (None, None, text.to_owned())
            }
            AddressType::InternetAddress => {
                let (class, scheme) = check_internet(text)?;
                (Some(class), Some(scheme), canonical_internet(text, scheme))
            }
        };
        Ok(Self {
            ty,
            text,
            host,
            scheme,
        })
    }

    /// The type.
    #[must_use]
    pub const fn address_type(&self) -> AddressType {
        self.ty
    }

    /// The stored text: for an internet address the canonical form (lower-case scheme and host), so two spellings of one place are
    /// equal; a local path as it was given.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// For an internet address: its scheme; `None` for a local path.
    #[must_use]
    pub const fn scheme(&self) -> Option<Scheme> {
        self.scheme
    }

    /// For an internet address: where its host points; `None` for a local path.
    #[must_use]
    pub const fn host_class(&self) -> Option<HostClass> {
        self.host
    }
}

fn is_separator(c: char) -> bool {
    c == '/' || c == '\\'
}

fn check_local_path(text: &str) -> Result<(), AddressRefused> {
    let bytes = text.as_bytes();
    let drive = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/');
    // two separators at the start, in any mix (`//`, `\\\\`, `/\\`, `\\/`), are a UNC or device path (SMB with the person's credentials, `\\?\`, `\\.\`), never a local place
    let mut lead = text.chars().take(2);
    if lead.next().is_some_and(is_separator) && lead.next().is_some_and(is_separator) {
        return Err(AddressRefused::NetworkPath);
    }
    if !(text.starts_with('/') || drive) {
        return Err(AddressRefused::NotAbsolute);
    }
    if text.split(['/', '\\']).any(|segment| segment == "..") {
        return Err(AddressRefused::ParentSegment);
    }
    Ok(())
}
