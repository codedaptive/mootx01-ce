//! The port-suffix rule shared by the Origin and Host checks.

/// True if `suffix` is the remainder after a loopback host in an Origin or a Host
/// header: either empty (bare host) or `:` followed by one or more ASCII digits
/// (port).
/// Rejects `.evil`, `@user`, path components, and any other trailing content.
pub(super) fn is_valid_origin_suffix(suffix: &str) -> bool {
    suffix.is_empty()
        || suffix.strip_prefix(':').is_some_and(|port| {
            !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())
        })
}
