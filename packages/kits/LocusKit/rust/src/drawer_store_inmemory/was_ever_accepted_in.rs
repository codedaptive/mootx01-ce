//! `was_ever_accepted_in`.
use super::*;

/// Whether a drawer row was ever accepted: its state is accepted now, it
/// carries the sticky operational bit 31, or its audit trail holds an event
/// whose before or after state is accepted. The audit trail covers rows
/// accepted before bit 31 existed; it is this device's log and does not sync,
/// which is what the bit is for. Read through the caller's transaction. A row
/// whose id is not a UUID has no audit row key, so only its bits are read
/// (`row_id` `None`). Crate-visible so the inbound sync seam reads the same
/// three signs (`inbound_sync`; LOCUSKIT_SPEC § S-3 protects the row, At the
/// sync seam).
pub(crate) fn was_ever_accepted_in(
    adjective: i64,
    operational: i64,
    row_id: Option<Uuid>,
    audit_log: &dyn persistence_kit::audit_log::AuditLog,
) -> persistence_kit::error::StorageResult<bool> {
    let accepted = State::Accepted.raw_value();
    if adjective & 0x3F == accepted || operational & DrawerFeatureFlags::EVER_ACCEPTED != 0 {
        return Ok(true);
    }
    let Some(row_id) = row_id else { return Ok(false) };
    Ok(audit_log.events_for_row(row_id)?.iter().any(|event| {
        event.after_adjective & 0x3F == accepted
            || event.before_adjective.is_some_and(|before| before & 0x3F == accepted)
    }))
}
