use super::*;

/// Open the SQLite estate at `path` for maintenance as the `aria-mcp-default`
/// owner (`EstateRegistry::new_sqlite_for_maintenance_with_report_at`), at the
/// command's `now_ms`, without seeding content. It migrates nothing: an estate that
/// needs migration is refused. Each step that opens the registry does so here.
/// That owner API returns an opaque `String`, so its error is owner text labelled
/// with the crate and function (S-134).
pub(super) fn maintenance_registry(path: &str, now_ms: i64) -> Result<aria_mcp::estate_registry::EstateRegistry, StepCause> {
    aria_mcp::estate_registry::EstateRegistry::new_sqlite_for_maintenance_with_report_at(path, "aria-mcp-default", now_ms)
        .map(|(registry, _report)| registry)
        .map_err(|text| StepCause::owner_text("AriaMcpKit estate_registry::EstateRegistry::new_sqlite_for_maintenance_with_report_at", text))
}
