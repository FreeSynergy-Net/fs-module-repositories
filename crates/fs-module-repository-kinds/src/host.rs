//! The class of the host of an internet address: public, or one of the places a repository record must not reach.
//!
//! Pattern: Specification as a function - a pure look at the LITERAL host (an address literal or a name); no name is resolved here.
//! LIMIT (named): a public-looking name can still resolve to a private address; the connection layer checks the resolved address too
//! (card) and is the last guard.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Where a host points, read from its literal form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HostClass {
    /// Nothing says it is local.
    Public,
    /// Loopback (`127.0.0.0/8`, `::1`, `localhost`, `*.localhost`).
    Loopback,
    /// Link-local (`169.254.0.0/16`, `fe80::/10`).
    LinkLocal,
    /// A private range (`10/8`, `172.16/12`, `192.168/16`, `100.64/10`, `fc00::/7`), a local-only name (`*.local`, `*.internal`, `*.lan`,
    /// `*.home.arpa`) or a name of one label (found through a search domain).
    Private,
    /// Not a place to connect to: `0.0.0.0/8`, broadcast, multicast (`224/4`, `ff00::/8`), the reserved block `240/4`, the benchmark
    /// block `198.18/15`.
    Reserved,
}

impl HostClass {
    /// True for every class but [`HostClass::Public`]: a place only a kind that allows a local server may point at.
    #[must_use]
    pub const fn is_local(self) -> bool {
        !matches!(self, Self::Public)
    }

    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Loopback => "loopback",
            Self::LinkLocal => "link-local",
            Self::Private => "private",
            Self::Reserved => "reserved",
        }
    }

    /// The class of `host` (no brackets, lower case or not).
    #[must_use]
    pub fn of(host: &str) -> Self {
        if let Ok(ip) = host.parse::<IpAddr>() {
            return of_ip(ip);
        }
        let name = host.trim_end_matches('.').to_ascii_lowercase();
        if name == "localhost" || name.ends_with(".localhost") {
            return Self::Loopback;
        }
        let local_suffix = ["local", "internal", "lan", "home.arpa"]
            .iter()
            .any(|suffix| name == *suffix || name.ends_with(&format!(".{suffix}")));
        if local_suffix || !name.contains('.') {
            return Self::Private;
        }
        Self::Public
    }
}

fn of_ip(ip: IpAddr) -> HostClass {
    match ip {
        IpAddr::V4(v4) => of_v4(v4),
        IpAddr::V6(v6) => of_v6(v6),
    }
}

fn of_v4(ip: Ipv4Addr) -> HostClass {
    let [a, b, ..] = ip.octets();
    if ip.is_loopback() {
        HostClass::Loopback
    } else if a == 0
        || ip.is_broadcast()
        || ip.is_multicast()
        || a >= 240
        || (a == 198 && (b == 18 || b == 19))
    {
        HostClass::Reserved
    } else if ip.is_link_local() {
        HostClass::LinkLocal
    } else if ip.is_private() || (a == 100 && (64..=127).contains(&b)) {
        HostClass::Private
    } else {
        HostClass::Public
    }
}

/// The class of a v6 address: the v6 forms that CARRY a v4 address (mapped, compatible, 6to4, NAT64) are classed by that v4 address.
fn of_v6(ip: Ipv6Addr) -> HostClass {
    let seg = ip.segments();
    let octets = ip.octets();
    let embedded =
        |at: usize| Ipv4Addr::new(octets[at], octets[at + 1], octets[at + 2], octets[at + 3]);
    if ip.is_loopback() {
        HostClass::Loopback
    } else if ip.is_unspecified() {
        HostClass::Reserved
    } else if let Some(v4) = ip.to_ipv4_mapped() {
        of_v4(v4)
    } else if seg[..6] == [0; 6] || seg[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
        // the v4-compatible form `::a.b.c.d` and NAT64 `64:ff9b::/96` carry the v4 address in the last 32 bits
        of_v4(embedded(12))
    } else if seg[0] == 0x64 && seg[1] == 0xff9b && seg[2] == 1 {
        HostClass::Private
    } else if seg[0] == 0x2002 {
        of_v4(embedded(2))
    } else if seg[0] == 0x2001 && seg[1] == 0 {
        // Teredo hides the client address (inverted) in the tail; no repository lives at a tunnel address
        HostClass::Reserved
    } else if seg[0] & 0xff00 == 0xff00 {
        HostClass::Reserved
    } else if seg[0] & 0xffc0 == 0xfe80 {
        HostClass::LinkLocal
    } else if seg[0] & 0xffc0 == 0xfec0 || seg[0] & 0xfe00 == 0xfc00 {
        HostClass::Private
    } else {
        HostClass::Public
    }
}
