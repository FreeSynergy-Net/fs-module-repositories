//! The name of a source and the list of accepted sources.
//!
//! Pattern: Aggregate with invariants - the list is the only way to add, switch or remove a source; a removed name is retired for good (no new
//! source inherits the keys or the floor of an old one); the REFERENCE source (ours) is
//! there from the start and cannot be removed or switched off; an address is admitted through the kind registry of
//! `fs-module-repository-kinds` before it is stored; a name is taken once. Adding a source never adds a key (trust is a separate step).

use fs_module_repository_kinds::{Address, AddressType, KindRegistry};

/// The name of a source: lower-case letters, digits, `-`, `.`, `_`, 1 to 64 characters.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId(String);

impl SourceId {
    /// Checks the spelling.
    ///
    /// # Errors
    /// [`SourceRefused::Name`].
    pub fn new(text: &str) -> Result<Self, SourceRefused> {
        let good = !text.is_empty()
            && text.len() <= 64
            && text.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'.' | b'_')
            });
        if good {
            Ok(Self(text.to_owned()))
        } else {
            Err(SourceRefused::Name)
        }
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Why the list refused a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceRefused {
    /// A badly spelled name.
    Name,
    /// The name is taken.
    Taken,
    /// No such source.
    Unknown,
    /// The reference source cannot be removed or switched off.
    Reference,
    /// The name was used by a source that was removed; a name is never given to another address (its pinned keys and its floor are
    /// keyed by the name and must not pass to a new source).
    Retired,
    /// The address is not admitted for the kind (the code of the reason is in the first field).
    Address(&'static str),
}

impl SourceRefused {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Name => "source-name",
            Self::Taken => "source-taken",
            Self::Unknown => "source-unknown",
            Self::Reference => "source-reference",
            Self::Retired => "source-retired",
            Self::Address(code) => code,
        }
    }
}

/// One accepted source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    id: SourceId,
    address: Address,
    enabled: bool,
    reference: bool,
}

impl Source {
    /// The name.
    #[must_use]
    pub const fn id(&self) -> &SourceId {
        &self.id
    }

    /// The checked address.
    #[must_use]
    pub const fn address(&self) -> &Address {
        &self.address
    }

    /// Whether it is read.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Whether it is the reference source.
    #[must_use]
    pub const fn is_reference(&self) -> bool {
        self.reference
    }
}

/// The accepted sources of one kind of repository.
#[derive(Clone, Debug)]
pub struct SourceList {
    kind: String,
    sources: Vec<Source>,
    retired: Vec<SourceId>,
}

impl SourceList {
    /// A list of the kind `kind` with its reference source, which is admitted like any other address.
    ///
    /// # Errors
    /// [`SourceRefused`] when the reference address is not admitted for the kind.
    pub fn new(
        kinds: &KindRegistry,
        kind: &str,
        reference: (&str, &str),
    ) -> Result<Self, SourceRefused> {
        let mut list = Self {
            kind: kind.to_owned(),
            sources: Vec::new(),
            retired: Vec::new(),
        };
        list.insert(kinds, reference.0, reference.1, true)?;
        Ok(list)
    }

    fn insert(
        &mut self,
        kinds: &KindRegistry,
        id: &str,
        address: &str,
        reference: bool,
    ) -> Result<(), SourceRefused> {
        let id = SourceId::new(id)?;
        if self.sources.iter().any(|s| s.id == id) {
            return Err(SourceRefused::Taken);
        }
        if self.retired.contains(&id) {
            return Err(SourceRefused::Retired);
        }
        let address = kinds
            .admit(&self.kind, AddressType::InternetAddress, address)
            .map_err(|refused| SourceRefused::Address(refused.code()))?;
        self.sources.push(Source {
            id,
            address,
            enabled: true,
            reference,
        });
        Ok(())
    }

    /// Adds a source (enabled). It brings no key.
    ///
    /// # Errors
    /// [`SourceRefused`]: bad name, name taken, address not admitted for the kind.
    pub fn add(
        &mut self,
        kinds: &KindRegistry,
        id: &str,
        address: &str,
    ) -> Result<(), SourceRefused> {
        self.insert(kinds, id, address, false)
    }

    /// Switches a source on or off.
    ///
    /// # Errors
    /// [`SourceRefused::Unknown`], or [`SourceRefused::Reference`] when asked to switch the reference source off.
    pub fn switch(&mut self, id: &SourceId, enabled: bool) -> Result<(), SourceRefused> {
        let source = self
            .sources
            .iter_mut()
            .find(|s| &s.id == id)
            .ok_or(SourceRefused::Unknown)?;
        if source.reference && !enabled {
            return Err(SourceRefused::Reference);
        }
        source.enabled = enabled;
        Ok(())
    }

    /// Removes a source.
    ///
    /// # Errors
    /// [`SourceRefused::Unknown`], or [`SourceRefused::Reference`] for the reference source.
    pub fn remove(&mut self, id: &SourceId) -> Result<(), SourceRefused> {
        let at = self
            .sources
            .iter()
            .position(|s| &s.id == id)
            .ok_or(SourceRefused::Unknown)?;
        if self.sources[at].reference {
            return Err(SourceRefused::Reference);
        }
        let gone = self.sources.remove(at);
        self.retired.push(gone.id);
        Ok(())
    }

    /// The sources, in the order they were added (the reference source first).
    #[must_use]
    pub fn all(&self) -> &[Source] {
        &self.sources
    }

    /// The names of removed sources: they are never used again.
    #[must_use]
    pub fn retired(&self) -> &[SourceId] {
        &self.retired
    }

    /// The source of a name.
    #[must_use]
    pub fn get(&self, id: &SourceId) -> Option<&Source> {
        self.sources.iter().find(|s| &s.id == id)
    }
}
