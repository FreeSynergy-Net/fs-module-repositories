//! The semantic version form.
//!
//! Pattern: Specification (one check function over the text).

use crate::Refusal;

fn numeric(part: &str) -> bool {
    !part.is_empty()
        && part.bytes().all(|byte| byte.is_ascii_digit())
        && (part == "0" || !part.starts_with('0'))
}

fn identifiers(part: &str, leading_zero_numeric_is_wrong: bool) -> bool {
    !part.is_empty()
        && part.split('.').all(|item| {
            !item.is_empty()
                && item
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                && (!leading_zero_numeric_is_wrong
                    || !item.bytes().all(|byte| byte.is_ascii_digit())
                    || numeric(item))
        })
}

/// Check a semantic version: `MAJOR.MINOR.PATCH`, then an optional `-pre-release` and an optional `+build`.
///
/// # Errors
/// `VersionForm` when it is not one.
pub fn check_version(text: &str) -> Result<(), Refusal> {
    let (rest, build) = text
        .split_once('+')
        .map_or((text, None), |(rest, build)| (rest, Some(build)));
    let (core, pre) = rest
        .split_once('-')
        .map_or((rest, None), |(core, pre)| (core, Some(pre)));
    let numbers: Vec<&str> = core.split('.').collect();
    let good = numbers.len() == 3
        && numbers.iter().all(|part| numeric(part))
        && pre.is_none_or(|part| identifiers(part, true))
        && build.is_none_or(|part| identifiers(part, false));
    if good {
        Ok(())
    } else {
        Err(Refusal::VersionForm)
    }
}
