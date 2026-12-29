//! The Origin-header check `request_gate` applies to every request (CSRF guard).

use super::origin_suffix::is_valid_origin_suffix;
use super::trim_ows::trim_ows;

/// True if the Origin header is acceptable on a request: absent or empty after
/// trimming SP and HTAB only (S-672) (curl / native fetch), or an exact loopback
/// origin. Any other origin, including one carrying CR, LF or a Unicode space, is
/// refused 403 by `request_gate`, on every method and route (CSRF guard).
///
/// The check parses the scheme prefix and then validates the suffix after the
/// loopback host is empty or a port (`:<digits>`). Prefix-only comparison would
/// accept attacker-owned names like `localhost.evil` or `127.0.0.1.evil`.
pub fn is_origin_allowed(origin: Option<&str>) -> bool {
    match origin.map(trim_ows) {
        None | Some("") => true,
        Some(o) => is_loopback_origin(o),
    }
}

/// True if `origin` is an exact loopback origin: scheme is http/https, host is
/// `localhost`, `127.0.0.1`, or `[::1]`, and the only suffix after the host is
/// an optional port (`:` followed by ASCII digits only).
fn is_loopback_origin(origin: &str) -> bool {
    let lo = origin.to_ascii_lowercase();
    [
        "http://127.0.0.1",
        "http://localhost",
        "https://127.0.0.1",
        "https://localhost",
        "http://[::1]",
        "https://[::1]",
    ]
    .iter()
    .any(|prefix| lo.strip_prefix(prefix).is_some_and(is_valid_origin_suffix))
}
