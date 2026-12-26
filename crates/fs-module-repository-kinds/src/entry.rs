//! One repository kind as data.
//!
//! Pattern: Data entry + Specification (`widens_trust`) - an entry is plain values, never code: the behaviour of a kind comes from
//! these values and from the registered format, never from a match over kind names. The attributes that WIDEN trust (a local server
//! allowed, writable, no signature needed) are named in one place so the registry can refuse them from a contributor that is not
//! trusted.

use std::collections::BTreeSet;

use fs_core_registry::Keyed;

use crate::address::AddressType;
use crate::internet::Scheme;

/// The key of the general entry: any address type, the person picks the format. Always there.
pub const GENERAL: &str = "general";

/// How a repository of this kind refreshes by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refresh {
    /// Only when the person asks.
    Manual,
    /// Every this many seconds (at least 60).
    Every(u32),
}

/// Who a contributor is, as far as the registry knows (decided by the caller from the signature and the pinned keys it checked).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provenance {
    /// A signed package of ours.
    Ours,
    /// A source the person accepted, with its pinned keys.
    Accepted,
    /// Anyone else.
    Other,
}

impl Provenance {
    /// Whether this contributor may add an entry that widens trust.
    #[must_use]
    pub const fn may_widen(self) -> bool {
        matches!(self, Self::Ours | Self::Accepted)
    }
}

/// Why an entry was not built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EntryRefused {
    /// The name is empty, too long or not lower case letters, digits, `-`, `.`, `_`.
    Name,
    /// No address type allowed.
    NoAddressType,
    /// The format name is empty or badly spelled.
    Format,
    /// A refresh interval under 60 seconds.
    Refresh,
    /// No scheme allowed.
    NoScheme,
}

impl EntryRefused {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Name => "kind-name",
            Self::NoAddressType => "kind-no-address-type",
            Self::Format => "kind-format",
            Self::Refresh => "kind-refresh",
            Self::NoScheme => "kind-no-scheme",
        }
    }
}

/// What a kind may do beyond reading signed content from a public place. The narrow default grants nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trust {
    /// Whether the kind can be written to.
    pub writable: bool,
    /// Whether an internet address may point at a local place (loopback, link-local, private), e.g. a self-hosted git.
    pub local_server_allowed: bool,
    /// Whether content must be signed to be accepted (true unless the entry says otherwise).
    pub signature_required: bool,
}

impl Trust {
    /// The narrow default: read only, no local server, signature required.
    pub const NARROW: Self = Self {
        writable: false,
        local_server_allowed: false,
        signature_required: true,
    };

    /// Whether this gives more than the narrow default.
    #[must_use]
    pub const fn widens(self) -> bool {
        self.writable || self.local_server_allowed || !self.signature_required
    }
}

/// One repository kind. The fields are private: the refresh bound and the trust values change only through the checked builders.
///
/// ```compile_fail,E0616
/// use fs_module_repository_kinds::{AddressType, KindEntry, Refresh};
/// let mut entry = KindEntry::new("x", &[AddressType::InternetAddress], None).unwrap();
/// entry.refresh = Refresh::Every(1);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindEntry {
    name: String,
    address_types: BTreeSet<AddressType>,
    schemes: BTreeSet<Scheme>,
    format: Option<String>,
    tree: bool,
    refresh: Refresh,
    trust: Trust,
}

fn spelled(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 64
        && text.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'.' | b'_')
        })
}

impl KindEntry {
    /// A narrow entry: not a tree, manual refresh, read only, no local server, signature required.
    ///
    /// # Errors
    /// [`EntryRefused`] for a bad name, no address type, or a bad format name.
    pub fn new(
        name: &str,
        address_types: &[AddressType],
        format: Option<&str>,
    ) -> Result<Self, EntryRefused> {
        if !spelled(name) {
            return Err(EntryRefused::Name);
        }
        if address_types.is_empty() {
            return Err(EntryRefused::NoAddressType);
        }
        if format.is_some_and(|f| !spelled(f)) {
            return Err(EntryRefused::Format);
        }
        Ok(Self {
            name: name.to_owned(),
            address_types: address_types.iter().copied().collect(),
            schemes: BTreeSet::from([Scheme::Https]),
            format: format.map(str::to_owned),
            tree: false,
            refresh: Refresh::Manual,
            trust: Trust::NARROW,
        })
    }

    /// The schemes an internet address of this kind may have (default: `https` only). `ssh` uses the person's keys and agent, so an
    /// entry that takes it widens trust.
    ///
    /// # Errors
    /// [`EntryRefused::NoScheme`] for an empty list.
    pub fn with_schemes(mut self, schemes: &[Scheme]) -> Result<Self, EntryRefused> {
        if schemes.is_empty() {
            return Err(EntryRefused::NoScheme);
        }
        self.schemes = schemes.iter().copied().collect();
        Ok(self)
    }

    /// Whether an internet address with this scheme is allowed.
    #[must_use]
    pub fn allows_scheme(&self, scheme: Scheme) -> bool {
        self.schemes.contains(&scheme)
    }

    /// The default refresh, checked: an interval under 60 seconds is refused.
    ///
    /// # Errors
    /// [`EntryRefused::Refresh`].
    pub fn with_refresh(mut self, refresh: Refresh) -> Result<Self, EntryRefused> {
        if matches!(refresh, Refresh::Every(seconds) if seconds < 60) {
            return Err(EntryRefused::Refresh);
        }
        self.refresh = refresh;
        Ok(self)
    }

    /// Whether the content is a tree (one root directory).
    #[must_use]
    pub fn with_tree(mut self, tree: bool) -> Self {
        self.tree = tree;
        self
    }

    /// What the kind may do beyond the narrow default.
    #[must_use]
    pub fn with_trust(mut self, trust: Trust) -> Self {
        self.trust = trust;
        self
    }

    /// Whether the content is a tree (one root directory).
    #[must_use]
    pub const fn tree(&self) -> bool {
        self.tree
    }

    /// The default refresh.
    #[must_use]
    pub const fn refresh(&self) -> Refresh {
        self.refresh
    }

    /// What the kind may do beyond the narrow default.
    #[must_use]
    pub const fn trust(&self) -> Trust {
        self.trust
    }

    /// The name (the key in the registry).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The allowed address types.
    pub fn address_types(&self) -> impl Iterator<Item = AddressType> + '_ {
        self.address_types.iter().copied()
    }

    /// Whether this type is allowed.
    #[must_use]
    pub fn allows(&self, ty: AddressType) -> bool {
        self.address_types.contains(&ty)
    }

    /// The format that reads the kind; `None` means the person picks it (the general entry).
    #[must_use]
    pub fn format(&self) -> Option<&str> {
        self.format.as_deref()
    }

    /// Whether this entry gives more trust than the narrow default: a local server allowed, writable, no signature needed, ANY local
    /// path (any file of the machine) or `ssh` (the person's keys and agent).
    #[must_use]
    pub fn widens_trust(&self) -> bool {
        self.trust.widens()
            || self.allows(AddressType::LocalPath)
            || self.allows_scheme(Scheme::Ssh)
    }
}

impl Keyed for KindEntry {
    fn key(&self) -> &str {
        &self.name
    }
}
