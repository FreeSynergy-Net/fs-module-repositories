# Changelog

## 0.1.0
1. First version: `read_crate_sources` and `read_pinned_owners`. The names are checked in the crate-name grammar and the repositories in their one form (`https://github.com/FreeSynergy-Net/<repo>` for sources, `FreeSynergy-Net/<repo>` for pins); unknown keys and lists over `MAX_BYTES` refuse the list; a refusal of the rules keeps its own code.
