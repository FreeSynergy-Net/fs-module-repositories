//! The registry of repository kinds.
//!
//! Pattern: Registry (one instance of `fs_core_registry::Registry`) + Specification (the admission of an address). The general entry
//! is always there and cannot be replaced (the key is taken); a domain MAY add its own entry through `contribute`, never has to. An
//! entry that widens trust is refused from a contributor that is not trusted. `admit` is the ONE place that decides whether an
//! address may be stored for a kind: the type must be allowed by the kind, the address must pass its type's check, and an internet
//! address that points at a local place needs a kind that allows a local server.

use fs_core_registry::Registry;

use crate::address::{Address, AddressRefused, AddressType};
use crate::entry::{GENERAL, KindEntry, Provenance};

/// Why a kind was not added.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum KindRefused {
    /// The name is taken (also the general entry).
    Taken(String),
    /// The entry widens trust and its contributor is not trusted.
    WidensTrust(String),
}

impl KindRefused {
    /// The stable code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Taken(_) => "kind-taken",
            Self::WidensTrust(_) => "kind-widens-trust",
        }
    }
}

/// Why an address was not admitted for a kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AdmitRefused {
    /// No kind of that name.
    UnknownKind,
    /// The kind does not take this address type.
    TypeNotAllowed,
    /// The kind does not take the scheme of this internet address.
    SchemeNotAllowed,
    /// The address broke the rule of its type.
    Address(AddressRefused),
    /// An internet address that points at a local place, for a kind that does not allow a local server.
    LocalPlace,
}

impl AdmitRefused {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::UnknownKind => "kind-unknown",
            Self::TypeNotAllowed => "kind-type-not-allowed",
            Self::SchemeNotAllowed => "kind-scheme-not-allowed",
            Self::Address(inner) => inner.code(),
            Self::LocalPlace => "address-local-place",
        }
    }
}

/// The kinds of repositories, in name order.
#[derive(Debug)]
pub struct KindRegistry {
    entries: Registry<KindEntry>,
}

impl Default for KindRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl KindRegistry {
    /// The registry with the general entry only.
    ///
    /// # Panics
    /// Never: the general entry is valid and the registry is empty.
    #[must_use]
    pub fn new() -> Self {
        let general = KindEntry::new(GENERAL, &[AddressType::InternetAddress], None)
            .expect("the general entry is valid");
        let mut entries = Registry::new();
        entries
            .register(Box::new(general))
            .expect("an empty registry takes the general entry");
        Self { entries }
    }

    /// Adds an entry of a contributor.
    ///
    /// # Errors
    /// [`KindRefused::Taken`] when the name is in use; [`KindRefused::WidensTrust`] when the entry widens trust and `from` may not.
    pub fn contribute(&mut self, entry: KindEntry, from: Provenance) -> Result<(), KindRefused> {
        if entry.widens_trust() && !from.may_widen() {
            return Err(KindRefused::WidensTrust(entry.name().to_owned()));
        }
        let name = entry.name().to_owned();
        // the name was spelled by `KindEntry::new`, so the only refusal left is a name that is taken
        self.entries
            .register(Box::new(entry))
            .map(|_| ())
            .map_err(|_| KindRefused::Taken(name))
    }

    /// Adds ALL entries of a contributor or none: a name taken (in the registry or twice in the list) and an entry that widens trust from
    /// a contributor that may not are checked for every entry BEFORE the first one is registered.
    ///
    /// # Errors
    /// [`KindRefused`] for the first entry that breaks a rule; the registry is unchanged.
    pub fn contribute_all(
        &mut self,
        entries: Vec<KindEntry>,
        from: Provenance,
    ) -> Result<(), KindRefused> {
        for (place, entry) in entries.iter().enumerate() {
            let twice = entries[..place]
                .iter()
                .any(|before| before.name() == entry.name());
            if twice || self.get(entry.name()).is_some() {
                return Err(KindRefused::Taken(entry.name().to_owned()));
            }
            if entry.widens_trust() && !from.may_widen() {
                return Err(KindRefused::WidensTrust(entry.name().to_owned()));
            }
        }
        for entry in entries {
            self.contribute(entry, from)?;
        }
        Ok(())
    }

    /// The entry of a kind.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&KindEntry> {
        self.entries.get(name)
    }

    /// The names of all kinds, in order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.keys()
    }

    /// Checks `text` as an address of type `ty` for the kind `kind` and answers the checked address.
    ///
    /// # Errors
    /// [`AdmitRefused`]: unknown kind, a type the kind does not take, a broken address, or a local place for a kind that does not
    /// allow a local server.
    pub fn admit(&self, kind: &str, ty: AddressType, text: &str) -> Result<Address, AdmitRefused> {
        let entry = self.get(kind).ok_or(AdmitRefused::UnknownKind)?;
        if !entry.allows(ty) {
            return Err(AdmitRefused::TypeNotAllowed);
        }
        let address = Address::parse(ty, text).map_err(AdmitRefused::Address)?;
        if address
            .scheme()
            .is_some_and(|scheme| !entry.allows_scheme(scheme))
        {
            return Err(AdmitRefused::SchemeNotAllowed);
        }
        if address.host_class().is_some_and(crate::HostClass::is_local)
            && !entry.trust().local_server_allowed
        {
            return Err(AdmitRefused::LocalPlace);
        }
        Ok(address)
    }
}
