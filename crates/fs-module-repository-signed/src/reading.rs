//! The ONE flow of a read: fetch, verify, parse, floor, keep.
//!
//! Pattern: Template method over ports - the order is fixed and is the security rule: the signature is verified BEFORE anything is
//! parsed (unsigned bytes never reach the format), the floor is asked AFTER the parse (its facts come from the signed catalog), and
//! the floor, the kept catalog and the state are written together and LAST (nothing moves on any refusal). A refusal ends the read as
//! `Refused` and changes nothing else. The result is a `Verified` proof: only this flow makes one.

use crate::floor::Admitted;
use crate::ports::{Fetch, Keep, Parse, Trust};
use crate::source::{Source, SourceId};
use crate::stamp::{Moment, Stamp};
use crate::state::ReadRefused;

/// A catalog that was fetched, verified, parsed and admitted by the floor, and kept.
#[derive(Debug)]
pub struct Verified<C> {
    source: SourceId,
    stamp: Stamp,
    catalog: C,
}

impl<C> Verified<C> {
    /// The source it came from.
    #[must_use]
    pub const fn source(&self) -> &SourceId {
        &self.source
    }

    /// The facts of the catalog.
    #[must_use]
    pub const fn stamp(&self) -> Stamp {
        self.stamp
    }

    /// The catalog.
    #[must_use]
    pub const fn catalog(&self) -> &C {
        &self.catalog
    }
}

/// Reads `source` at `now` through the ports.
///
/// # Errors
/// [`ReadRefused`]: the first problem; the state of the source is then `Refused` and nothing else was written.
pub fn read<P, K, C>(
    source: &Source,
    now: Moment,
    fetch: &dyn Fetch,
    trust: &dyn Trust,
    parse: &P,
    keep: &mut K,
) -> Result<Verified<C>, ReadRefused>
where
    P: Parse<Catalog = C>,
    C: Clone,
    K: Keep<C>,
{
    let id = source.id();
    if !source.enabled() {
        return Err(ReadRefused::NotReadable);
    }
    let running = keep
        .state(id)
        .begin(now)
        .map_err(|_| ReadRefused::NotReadable)?;
    keep.set_state(id, running).map_err(|_| ReadRefused::Keep)?;
    match run(source, now, fetch, trust, parse, keep) {
        Ok(verified) => Ok(verified),
        Err(why) => {
            // a refusal is written as the state only; the floor and the kept catalog stay as they were
            let _ = keep.set_state(id, running.refuse(why).unwrap_or(running));
            Err(why)
        }
    }
}

fn run<P, K, C>(
    source: &Source,
    now: Moment,
    fetch: &dyn Fetch,
    trust: &dyn Trust,
    parse: &P,
    keep: &mut K,
) -> Result<Verified<C>, ReadRefused>
where
    P: Parse<Catalog = C>,
    C: Clone,
    K: Keep<C>,
{
    let id = source.id();
    let fetched = fetch
        .fetch(id, source.address())
        .map_err(|_| ReadRefused::Fetch)?;
    if fetched.signature.is_empty() {
        return Err(ReadRefused::Signature);
    }
    // the digest is the verify side's word about exactly the bytes it verified; the format only reads the facts
    let digest = trust
        .verify(id, &fetched.bytes, &fetched.signature)
        .map_err(|_| ReadRefused::Signature)?;
    let (catalog, facts) = parse
        .parse(&fetched.bytes)
        .map_err(|_| ReadRefused::Parse)?;
    let stamp = Stamp::of(facts, digest);
    let proof: Admitted = keep
        .floors()
        .admit(id, stamp, now)
        .map_err(ReadRefused::Floor)?;
    let accepted = crate::state::ReadState::Reading(now)
        .accept(stamp.serial)
        .map_err(|_| ReadRefused::Keep)?;
    keep.commit(&proof, catalog.clone(), accepted)
        .map_err(|_| ReadRefused::Keep)?;
    Ok(Verified {
        source: id.clone(),
        stamp,
        catalog,
    })
}
