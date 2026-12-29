//! The check of an internet address.
//!
//! Pattern: Specification as functions - scheme, user part, host, port, each its own rule. The host is a name or an IP literal; a host
//! that is NOT a canonical IP literal but whose last label starts with a digit is refused (the WHATWG "ends in a number" rule): the
//! system resolvers read `127.1`, `0x7f.1`, `0177.0.0.1`, `2130706433` and `127.0.0.1.` as 127.0.0.1, and no top-level name starts
//! with a digit. A zone id (`%`) is refused (it is not a name character and the standard parser takes no zone).

use crate::address::AddressRefused;
use crate::host::HostClass;

/// The schemes an internet address may have (closed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scheme {
    /// `https`.
    Https,
    /// `ssh`: uses the person's keys and agent, so a kind that takes it widens trust.
    Ssh,
}

impl Scheme {
    /// The word in an address and in data.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Https => "https",
            Self::Ssh => "ssh",
        }
    }

    /// The scheme of a word (any case), or `None`.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        [Self::Https, Self::Ssh]
            .into_iter()
            .find(|s| s.word().eq_ignore_ascii_case(word))
    }
}

/// The canonical text of an address that `check_internet` accepted: lower-case scheme and host, no trailing dot on a host name, no
/// default port (443 for `https`, 22 for `ssh`); the user part, the other ports, the path and the query stay as written. Two
/// spellings of one place are one stored text.
pub(crate) fn canonical_internet(text: &str, scheme: Scheme) -> String {
    let rest = text.split_once("://").map_or(text, |(_, rest)| rest);
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    let (user, hostport) = match authority.rsplit_once('@') {
        Some((user, hostport)) => (Some(user), hostport),
        None => (None, authority),
    };
    let mut canonical = format!("{}://", scheme.word());
    if let Some(user) = user {
        canonical.push_str(user);
        canonical.push('@');
    }
    // `check_internet` accepted the text, so the split cannot fail; the fallback keeps the text lower-cased.
    let Ok((host, port)) = split_host_port(hostport) else {
        canonical.push_str(&hostport.to_ascii_lowercase());
        canonical.push_str(tail);
        return canonical;
    };
    let host = host.to_ascii_lowercase();
    if let Ok(v6) = host.parse::<std::net::Ipv6Addr>() {
        // one spelling of a v6 literal: the compressed form the standard type writes
        canonical.push('[');
        canonical.push_str(&v6.to_string());
        canonical.push(']');
    } else {
        canonical.push_str(host.strip_suffix('.').unwrap_or(&host));
    }
    let default_port = match scheme {
        Scheme::Https => "443",
        Scheme::Ssh => "22",
    };
    // `check_internet` accepted the port, so it is a number up to 65535; it is written as the number (no leading zeros)
    let written = port
        .and_then(|port| port.parse::<u16>().ok())
        .map(|port| port.to_string())
        .filter(|port| port != default_port);
    if let Some(port) = written {
        canonical.push(':');
        canonical.push_str(&port);
    }
    canonical.push_str(tail);
    canonical
}

pub(crate) fn check_internet(text: &str) -> Result<(HostClass, Scheme), AddressRefused> {
    if text.contains('#') {
        return Err(AddressRefused::Fragment);
    }
    let (scheme, rest) = text.split_once("://").ok_or(AddressRefused::Scheme)?;
    let scheme = Scheme::from_word(scheme).ok_or(AddressRefused::Scheme)?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    let (user, hostport) = match authority.rsplit_once('@') {
        Some((user, hostport)) => (Some(user), hostport),
        None => (None, authority),
    };
    if let Some(user) = user {
        // a password is a credential; `https` has no user part at all; `ssh` may name a user (`git@host`) and nothing more
        if scheme == Scheme::Https || user.is_empty() || user.contains(':') || user.contains('@') {
            return Err(AddressRefused::Credentials);
        }
    }
    let (host, port) = split_host_port(hostport)?;
    if let Some(port) = port {
        if port.is_empty() || port.len() > 5 || !port.bytes().all(|b| b.is_ascii_digit()) {
            return Err(AddressRefused::Port);
        }
        if port.parse::<u32>().map_or(true, |p| p > 65535) {
            return Err(AddressRefused::Port);
        }
    }
    let literal = host.parse::<std::net::IpAddr>().is_ok();
    let name_ok = !host.is_empty()
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.' || b == b'_');
    if !(literal || name_ok) || host.starts_with('.') {
        return Err(AddressRefused::Host);
    }
    // an empty label is refused anywhere but as the one trailing dot (`a..b`, `127.0.0.1..` would be read by the classes as other names)
    let bare = host.strip_suffix('.').unwrap_or(host);
    if !literal && bare.split('.').any(str::is_empty) {
        return Err(AddressRefused::Host);
    }
    let last = bare.rsplit('.').next().unwrap_or("");
    if !literal && last.bytes().next().is_some_and(|b| b.is_ascii_digit()) {
        return Err(AddressRefused::Host);
    }
    Ok((HostClass::of(host), scheme))
}

fn split_host_port(hostport: &str) -> Result<(&str, Option<&str>), AddressRefused> {
    if let Some(rest) = hostport.strip_prefix('[') {
        let (host, after) = rest.split_once(']').ok_or(AddressRefused::Host)?;
        return match after {
            "" => Ok((host, None)),
            _ => after
                .strip_prefix(':')
                .map(|port| (host, Some(port)))
                .ok_or(AddressRefused::Host),
        };
    }
    match hostport.rsplit_once(':') {
        Some((host, port)) => Ok((host, Some(port))),
        None => Ok((hostport, None)),
    }
}
