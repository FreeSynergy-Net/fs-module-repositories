//! The shape of the names in the lists: these lists decide who may publish, so a name or an address is checked, not trusted.
//!
//! Pattern: Specification (one check per form).

use crate::ImportRefused;

/// The largest list that is read, in bytes.
pub const MAX_BYTES: usize = 1 << 20;

const ORGANISATION: &str = "FreeSynergy-Net";

pub(crate) fn check_size(text: &str) -> Result<(), ImportRefused> {
    if text.len() > MAX_BYTES {
        Err(ImportRefused::TooLarge)
    } else {
        Ok(())
    }
}

/// A crate name: a letter first, then letters, digits, `-` or `_`; at most 64 bytes; no blank anywhere.
pub(crate) fn check_crate_name(name: &str) -> Result<(), ImportRefused> {
    let mut bytes = name.bytes();
    let first_is_letter = bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic());
    let rest_ok = bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
    if first_is_letter && rest_ok && name.len() <= 64 {
        Ok(())
    } else {
        Err(ImportRefused::NameForm(name.to_owned()))
    }
}

fn repository_name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 100
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

/// A source repository: `https://github.com/FreeSynergy-Net/<repo>`.
pub(crate) fn check_source_repository(address: &str) -> Result<(), ImportRefused> {
    let prefix = format!("https://github.com/{ORGANISATION}/");
    match address.strip_prefix(prefix.as_str()) {
        Some(name) if repository_name_ok(name) => Ok(()),
        _ => Err(ImportRefused::RepositoryForm(address.to_owned())),
    }
}

/// A pinned repository: `FreeSynergy-Net/<repo>`.
pub(crate) fn check_pinned_repository(address: &str) -> Result<(), ImportRefused> {
    let prefix = format!("{ORGANISATION}/");
    match address.strip_prefix(prefix.as_str()) {
        Some(name) if repository_name_ok(name) => Ok(()),
        _ => Err(ImportRefused::RepositoryForm(address.to_owned())),
    }
}
