# fs-module-repository-signed

The rules of reading a signed repository, with no network, no disk and no cryptography of its own (cut of 26.12.2026).

1. `Floors`: the rollback floor of each source. It moves only through an `Admitted` proof and never down. Refused: an older serial (rollback), the same serial with another digest (mix), a newer serial issued before the floor (backdated), a catalog past its expiry (freeze).
2. `ReadState`: never read, reading, accepted, refused; a read begins from any state but reading and ends only from reading.
3. `SourceList`: the accepted sources of a kind. The reference source is there from the start and cannot be removed or switched off; an address is admitted through the kind registry of `fs-module-repository-kinds`; adding a source brings no key.
4. `Schedule`: off, or every N seconds (at least 60).
5. `read`: the ONE flow over the ports `Fetch`, `Trust`, `Parse`, `Keep`: fetch, signature BEFORE parse, parse, floor, and the floor, kept catalog and state written together and last. A refusal moves nothing but the state. The result is a `Verified` proof.

Every rule has a red row: 11 mutants (each guard removed in turn: rollback, mixed, backdated, expiry, floor lowered by a stale proof, verify skipped, empty signature, reference removal, reference switch-off, interval bound, second read) were applied by hand on 26.12. and each one fails a row.

The verify primitive is the signing crate's, the catalog format is the format crate's, the store is the host's: they plug into the ports. Written with AI help (Claude Sonnet 5.5). Licence: MIT OR Apache-2.0.
