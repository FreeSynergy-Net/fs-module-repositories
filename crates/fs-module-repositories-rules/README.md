# fs-module-repositories-rules

The rules of the repositories module that are not data. The kinds (release, release-asset, pin, crate-source, crate-owner) are data in `sheet/commands.toml`; this crate holds only the checks the natives call before a write: the release state line, the digest form, a pin's target, one source repository per crate, and a pinned crate owner. Pure functions and values, no storage, no host. Written with AI help (Claude), named openly.
