// hydration/feed_audit_log_from_estate.rs — the per-drawer audit feed into a `UnifiedAuditLog`.

use locus_kit::{estate::Estate, error::LocusKitError};
use crate::audit::UnifiedAuditLog;
use super::bridge_audit_event;
/// Walk all drawers in an estate, collect their audit trails, bridge each
/// substrate `AuditEvent` to `UnifiedAuditEntry`, and accumulate into a
/// `UnifiedAuditLog`.
///
/// The unified log is keyed on SHA-256 content addresses so this is
/// idempotent — feeding the same events twice is a G-Set no-op.
pub(crate) fn feed_audit_log_from_estate(
    estate: &Estate,
) -> Result<UnifiedAuditLog, LocusKitError> {
    let mut log = UnifiedAuditLog::new();
    let drawers = estate.all_drawers()?;
    for drawer in &drawers {
        let events = estate.audit_trail(&drawer.id)?;
        for event in &events {
            let entries = bridge_audit_event(event);
            for entry in entries {
                log.add(entry);
            }
        }
    }
    Ok(log)
}
