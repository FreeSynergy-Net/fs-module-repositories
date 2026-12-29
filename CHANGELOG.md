# Changelog

## Unreleased

- First head (AI-written, Claude Sonnet 5.5): the closed address type, the host class, the kind entry and the registry of kinds with the trust rule.
- The standard kind entries `catalog`, `disk`, `git` as data (AI-written, Claude Sonnet 5.5).
- `parse_entries`: the TOML file form of kind entries (AI-written, Claude Sonnet 5.5).
- An internet address is stored in one canonical form (lower-case scheme and host; user part, port digits, path and query as written), so two spellings of one place are equal (AI-written, Claude Sonnet 5.5).
- The canonical form also drops a trailing dot of a host name and the default port (443 for `https`, 22 for `ssh`); an address with a fragment (`#...`) is refused (`address-fragment`), so a stored address always passes the connection endpoint (AI-written, Claude Sonnet 5.5).
- The canonical form writes a port as the number (no leading zeros) and a v6 literal in its compressed form (AI-written, Claude Sonnet 5.5).
