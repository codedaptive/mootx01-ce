use super::daemon_addr::daemon_addr;

/// The daemon's `/api/admin/estates` JSON matches `EstateAdminPayload`, so it
/// decodes directly.
///
/// Proxy `GET {base}/api/admin/estates` from the ARIA daemon and return the
/// decoded `EstateAdminPayload`, or `None` on any failure. `Some(daemon_base)`
/// selects that base without fallback; `None` uses `daemon_client::resolved_addr()`
/// per call. `MootManager::estates_payload` assigns this to `admin` in the EstatesPayload
/// envelope. HttpReadApi unions it with the host's local EstateAdmin section,
/// taking whole daemon rows on ASCII-case-insensitive UUID collisions. Local rows
/// keep their order, followed by daemon-only rows in daemon order. On proxy failure
/// the route retains the local section unchanged.
pub fn proxy_admin_estates(
    daemon_base: Option<&str>,
) -> Option<crate::admin_payloads::EstateAdminPayload> {
    let (host, port) = daemon_addr(daemon_base)?;
    let body = crate::daemon_client::get(&host, port, "/api/admin/estates")?;
    serde_json::from_slice::<crate::admin_payloads::EstateAdminPayload>(&body).ok()
}
