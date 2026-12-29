# fs-module-repositories-import

Reads the two lists of the old tool into values the kinds `crate-source` and `crate-owner` of the repositories module are written from: the crate sources (`[[crate]]` with `name` and `repository`) and the pinned crate owners (`[[pin]]` with `name` and `repo`). A list that names a crate twice (also as `-` and `_` or in another letter case) is refused as a whole. Nothing is stored here and nothing reads these values yet. Written with AI help (Claude), named openly.
