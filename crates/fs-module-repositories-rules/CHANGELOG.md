# Changelog

## 0.1.0
1. First version: `ReleaseState` (draft, signed, published, yanked: only the next state, no skip, no step back), `Digest` (`sha256:` + 64 lowercase hex), `PinTarget` (a commit or a semantic version, never both), `CrateSources` (one repository per crate name; `-`, `_` and letter case make no different name) and `check_owner` (a pinned owner names its repository).
2. Four refusals: `release-missing`, `release-gate-closed`, `flag-form` and `tag-form`; `check_tag` (a tag is `vX.Y.Z` or `<crate>-vX.Y.Z` and names the version of the release).
