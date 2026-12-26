# fs-module-repository-signed

The rules of reading a signed repository, with no network, no disk and no cryptography of its own (cut of 26.12.2026).

1. `Floors`: the rollback floor of each source. It moves only through an `Admitted` proof and never down. Refused: an older serial (rollback), the same serial with another digest (mix), a newer serial issued before the floor (backdated), a catalog past its expiry (freeze).
2. `ReadState`: never read, reading (since a moment), accepted, refused; a read begins from any state but a RECENT reading (a read older than the timeout was lost with its process; `recover` marks it interrupted at start) and ends only from reading.
3. `SourceList`: the accepted sources of a kind; a removed name is retired for good (no new source inherits its keys or floor). The reference source is there from the start and cannot be removed or switched off; an address is admitted through the kind registry of `fs-module-repository-kinds`; adding a source brings no key.
4. `Schedule`: off, or every N seconds (at least 60).
5. `read`: the ONE flow over the ports `Fetch`, `Trust`, `Parse`, `Keep`: fetch, signature BEFORE parse, parse, floor, and the floor, kept catalog and state written together and last. A refusal moves nothing but the state. The result is a `Verified` proof.

Every rule has a red row: 18 mutants (each guard removed in turn on 26.12.: rollback, mixed, backdated, expiry, future issue, a floor lowered by a stale proof or moved without the re-check at the write, verify skipped, empty signature, a digest not from the verify side, an expiry-less catalog, reference removal and switch-off, interval bound, a second read while one runs, a lost read never replaced, an interrupted read not recovered, a retired name reused) were applied by hand and each one fails a row.

The verify primitive is the signing crate's, the catalog format is the format crate's, the store is the host's: they plug into the ports. Written with AI help (Claude Sonnet 5.5). Licence: MIT OR Apache-2.0.
