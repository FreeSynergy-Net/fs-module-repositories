# fs-module-repository-kinds

What a repository KIND is, as data, and the one registry of kinds (user decisions of 26.12.2026: ONE object kind `repository`, kinds are registry entries, the address has a closed type, no automatic own repository).

1. `AddressType`: `local-path` or `internet-address`. `Address::parse` checks by type: a local path is absolute with no `..`; an internet address has the scheme `https` or `ssh`, a host, an optional port, no password (and no user part on `https`).
2. `HostClass`: where the host of an internet address points, read from its literal (public, loopback, link-local, private). A repository record must not reach a local place unless its kind allows a local server.
3. `KindEntry`: name, allowed address types, allowed schemes (default `https` only), the format that reads it, tree, refresh and the trust values (writable, local server allowed, signature required). Plain data.
4. `KindRegistry`: one instance of the `fs-core-registry` pattern with the general entry (any `https` address) always there. An entry that WIDENS trust (local server, writable, no signature needed, any local path, `ssh`) comes only from a signed package of ours or a source the person accepted. `admit` is the one place that decides whether an address may be stored for a kind.

5. `standard_entries` and `KindRegistry::with_standard`: the kinds we already know as data: `catalog` (https, read only, signed, daily; widens nothing), `disk` (a local path, a written tree) and `git` (local path, https or ssh, a written tree); the last two widen trust, so they come from a signed package of ours.
6. `parse_entries`: the FILE FORM of entries (TOML, one `[[kind]]` table each, kebab-case keys, unknown keys and words refuse the whole file; no provenance in the file): a signed package of ours carries entries in this form. See the module doc of `src/file.rs` for the keys.

Not here: the object host and its records, the vault, the connection layer. Named limit: the host check reads the literal; the connection layer must check the resolved address too.

AI participation: written with Claude (Anthropic); see the commit trailers. Licence: MIT OR Apache-2.0.
