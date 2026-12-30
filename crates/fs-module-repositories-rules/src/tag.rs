//! The form of a release tag and its agreement with the version of the release.
//!
//! A tag is either the lockstep form `vX.Y.Z` (every crate of the repository at that version) or the per-crate form `<crate>-vX.Y.Z` (the one crate
//! it releases). The version in it is plain: three numbers, no leading zero, no pre-release, no build suffix. The tag of a release record must name
//! the version of that record.
//!
//! Pattern: Specification (one check function over the two texts).

use crate::Refusal;

fn plain(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|part| {
            !part.is_empty()
                && part.bytes().all(|byte| byte.is_ascii_digit())
                && (part.len() == 1 || !part.starts_with('0'))
        })
}

fn crate_name(name: &str) -> bool {
    let edge = |byte: Option<&u8>| byte.is_some_and(u8::is_ascii_alphanumeric);
    edge(name.as_bytes().first())
        && edge(name.as_bytes().last())
        && name.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
        })
}

/// Check that `tag` is `vX.Y.Z` or `<crate>-vX.Y.Z` and that its version is `version`.
///
/// # Errors
/// `TagForm` when the tag is neither form, its version is not plain, or it names another version than `version`.
pub fn check_tag(tag: &str, version: &str) -> Result<(), Refusal> {
    let tagged = if let Some(plain_version) = tag.strip_prefix('v').filter(|text| plain(text)) {
        plain_version
    } else {
        let (name, text) = tag.rsplit_once("-v").ok_or(Refusal::TagForm)?;
        if !crate_name(name) || !plain(text) {
            return Err(Refusal::TagForm);
        }
        text
    };
    if tagged == version {
        Ok(())
    } else {
        Err(Refusal::TagForm)
    }
}
