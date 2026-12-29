/// Resolve one daemon address for both proxies. An explicit base must not fall
/// back to the process environment or a live daemon when it cannot be parsed.
pub(super) fn daemon_addr(daemon_base: Option<&str>) -> Option<(String, u16)> {
    match daemon_base {
        Some(base) => crate::daemon_client::parse_base_url(base),
        None => Some(crate::daemon_client::resolved_addr()),
    }
}
