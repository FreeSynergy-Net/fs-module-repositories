//! The fakes of the ports: they count what was called, so a row can prove that a refused read never reached the next step.
//!
//! Pattern: Test double - one struct per port with the answer it gives and a counter of its calls.

#![allow(dead_code, reason = "each test file uses some of the fakes")]

use std::cell::Cell;
use std::collections::BTreeMap;

use fs_module_repository_kinds::{Address, KindRegistry};
use fs_module_repository_signed::{
    Admitted, Digest, Facts, Failed, Fetch, Fetched, Floors, Keep, Moment, Parse, ReadState,
    Serial, Source, SourceId, SourceList, Trust, read,
};

pub fn id(text: &str) -> SourceId {
    SourceId::new(text).expect("id")
}

/// A list with the reference source `ours` at an https address; returns its source.
pub fn reference() -> Source {
    let kinds = KindRegistry::new();
    let list = SourceList::new(
        &kinds,
        "general",
        ("ours", "https://repository.example.org/catalog"),
    )
    .expect("list");
    list.all()[0].clone()
}

/// What the format reads out of a catalog, plus the digest byte the verify side will give for ITS bytes.
#[derive(Clone, Copy)]
pub struct Wanted {
    pub facts: Facts,
    pub digest: u8,
}

pub fn stamp(serial: u64, issued: i64, expires: i64, digest: u8) -> Wanted {
    Wanted {
        facts: Facts {
            serial: Serial(serial),
            issued: Moment(issued),
            expires: Moment(expires),
        },
        digest,
    }
}

pub struct FakeFetch {
    pub answer: Result<Fetched, Failed>,
    pub calls: Cell<u32>,
}

impl FakeFetch {
    /// A signed catalog whose bytes are the single byte `bytes`: the fake verify gives a digest made from the bytes it verified.
    pub fn signed_bytes(bytes: u8) -> Self {
        Self {
            answer: Ok(Fetched {
                bytes: vec![bytes],
                signature: b"signature".to_vec(),
            }),
            calls: Cell::new(0),
        }
    }

    pub fn signed() -> Self {
        Self::signed_bytes(1)
    }
}

impl Fetch for FakeFetch {
    fn fetch(&self, _source: &SourceId, _address: &Address) -> Result<Fetched, Failed> {
        self.calls.set(self.calls.get() + 1);
        self.answer.clone()
    }
}

pub struct FakeTrust {
    pub verdict: Result<(), Failed>,
    pub calls: Cell<u32>,
}

impl FakeTrust {
    pub fn good() -> Self {
        Self {
            verdict: Ok(()),
            calls: Cell::new(0),
        }
    }
}

impl Trust for FakeTrust {
    fn verify(
        &self,
        _source: &SourceId,
        bytes: &[u8],
        _signature: &[u8],
    ) -> Result<Digest, Failed> {
        self.calls.set(self.calls.get() + 1);
        // a stand-in for SHA-256: the digest depends only on the bytes that were verified
        self.verdict
            .map(|()| Digest([bytes.first().copied().unwrap_or(0); 32]))
    }
}

pub struct FakeParse {
    pub answer: Result<Facts, Failed>,
    pub calls: Cell<u32>,
}

impl FakeParse {
    pub fn giving(wanted: Wanted) -> Self {
        Self {
            answer: Ok(wanted.facts),
            calls: Cell::new(0),
        }
    }
}

impl Parse for FakeParse {
    type Catalog = String;

    fn parse(&self, _bytes: &[u8]) -> Result<(String, Facts), Failed> {
        self.calls.set(self.calls.get() + 1);
        self.answer
            .map(|facts| (format!("catalog-{}", facts.serial.0), facts))
    }
}

#[derive(Default)]
pub struct MemoryKeep {
    pub floors: Floors,
    pub states: BTreeMap<SourceId, ReadState>,
    pub kept: BTreeMap<SourceId, String>,
    pub commit_fails: bool,
    pub proofs: Vec<Admitted>,
}

impl MemoryKeep {
    pub fn state_of(&self, source: &str) -> ReadState {
        self.states
            .get(&id(source))
            .copied()
            .unwrap_or(ReadState::NeverRead)
    }
}

impl Keep<String> for MemoryKeep {
    fn state(&self, source: &SourceId) -> ReadState {
        self.states
            .get(source)
            .copied()
            .unwrap_or(ReadState::NeverRead)
    }

    fn floors(&self) -> &Floors {
        &self.floors
    }

    fn set_state(&mut self, source: &SourceId, state: ReadState) -> Result<(), Failed> {
        self.states.insert(source.clone(), state);
        Ok(())
    }

    fn commit(
        &mut self,
        proof: &Admitted,
        catalog: String,
        state: ReadState,
    ) -> Result<(), Failed> {
        if self.commit_fails {
            return Err(Failed);
        }
        self.floors.advance(proof).map_err(|_| Failed)?;
        self.proofs.push(proof.clone());
        self.kept.insert(proof.source().clone(), catalog);
        self.states.insert(proof.source().clone(), state);
        Ok(())
    }
}

pub const NOW: i64 = 1_000;

pub fn run(
    fetch: &FakeFetch,
    trust: &FakeTrust,
    parse: &FakeParse,
    keep: &mut MemoryKeep,
) -> Result<u64, &'static str> {
    read(&reference(), Moment(NOW), fetch, trust, parse, keep)
        .map(|verified| verified.stamp().serial.0)
        .map_err(fs_module_repository_signed::ReadRefused::code)
}

pub fn nothing_moved(keep: &MemoryKeep, floor_serial: Option<u64>) {
    assert_eq!(
        keep.floors.of(&id("ours")).map(|s| s.serial.0),
        floor_serial,
        "the floor stays"
    );
    assert_eq!(
        keep.kept.len(),
        usize::from(floor_serial.is_some()),
        "no catalog is kept"
    );
}
