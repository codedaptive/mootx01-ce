//! The Host-header check `request_gate` applies to every request (DNS-rebinding guard).

use super::origin_suffix::is_valid_origin_suffix;
use super::trim_ows::trim_ows;

/// True if the Host header is acceptable on a request: absent or empty after
/// trimming SP and HTAB only (S-672) (curl / native connections that omit the
/// Host header), or a loopback host with an optional port. Any other Host,
/// including one carrying CR, LF or a Unicode space, is refused 421 by
/// `request_gate`.
///
/// The host name is `127.0.0.1`, `localhost` or `[::1]`, compared
/// case-insensitively. After it comes either nothing, or `:` and one or more ASCII
/// digits. That is the suffix rule `is_origin_allowed` applies to Origin, so
/// `[::1]evil`, `localhost:` and `127.0.0.1:abc` are refused. An unbracketed `::1`
/// is refused too: a Host header carries no scheme, and the colons of a bare IPv6
/// literal cannot be told apart from a port separator.
///
/// Unlike `is_origin_allowed`, this does NOT strip a scheme prefix — the Host
/// header contains only `host` or `host:port`, never a scheme.
pub fn is_loopback_host(host: Option<&str>) -> bool {
    match host.map(trim_ows) {
        None | Some("") => true, // absent or empty — allow (curl / direct)
        Some(h) => {
            let lower = h.to_ascii_lowercase();
            ["127.0.0.1", "localhost", "[::1]"]
                .iter()
                .any(|name| lower.strip_prefix(name).is_some_and(is_valid_origin_suffix))
        }
    }
}
