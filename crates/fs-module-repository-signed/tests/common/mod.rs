//! The fakes of the ports: they count what was called, so a row can prove that a refused read never reached the next step.
//!
//! Pattern: Test double - one struct per port with the answer it gives and a counter of its calls.

#![allow(dead_code, reason = "each test file uses some of the fakes")]

use std::cell::Cell;
use std::collections::BTreeMap;

use fs_module_repository_kinds::{Address, KindRegistry};
use fs_module_repository_signed::{
    Admitted, Digest, Failed, Fetch, Fetched, Floors, Keep, Moment, Parse, ReadState, Serial,
    Source, SourceId, SourceList, Stamp, Trust,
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

pub fn stamp(serial: u64, issued: i64, expires: i64, digest: u8) -> Stamp {
    Stamp {
        serial: Serial(serial),
        issued: Moment(issued),
        expires: Moment(expires),
        digest: Digest([digest; 32]),
    }
}

pub struct FakeFetch {
    pub answer: Result<Fetched, Failed>,
    pub calls: Cell<u32>,
}

impl FakeFetch {
    pub fn signed() -> Self {
        Self {
            answer: Ok(Fetched {
                bytes: b"catalog".to_vec(),
                signature: b"signature".to_vec(),
            }),
            calls: Cell::new(0),
        }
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
    fn verify(&self, _source: &SourceId, _bytes: &[u8], _signature: &[u8]) -> Result<(), Failed> {
        self.calls.set(self.calls.get() + 1);
        self.verdict
    }
}

pub struct FakeParse {
    pub answer: Result<Stamp, Failed>,
    pub calls: Cell<u32>,
}

impl FakeParse {
    pub fn giving(stamp: Stamp) -> Self {
        Self {
            answer: Ok(stamp),
            calls: Cell::new(0),
        }
    }
}

impl Parse for FakeParse {
    type Catalog = String;

    fn parse(&self, _bytes: &[u8]) -> Result<(String, Stamp), Failed> {
        self.calls.set(self.calls.get() + 1);
        self.answer
            .map(|stamp| (format!("catalog-{}", stamp.serial.0), stamp))
    }
}

#[derive(Default)]
pub struct MemoryKeep {
    pub floors: Floors,
    pub states: BTreeMap<SourceId, ReadState>,
    pub kept: BTreeMap<SourceId, String>,
    pub commit_fails: bool,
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
        self.floors.advance(proof);
        self.kept.insert(proof.source().clone(), catalog);
        self.states.insert(proof.source().clone(), state);
        Ok(())
    }
}
