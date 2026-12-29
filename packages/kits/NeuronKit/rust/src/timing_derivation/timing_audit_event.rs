// timing_derivation/timing_audit_event.rs
//
// The `TimingAuditEvent` struct.

/// One audit event reduced to the fields the derivation reads. Constructed by
/// the caller from its own audit-event type so this engine stays free of
/// storage dependencies.
#[derive(Debug, Clone)]
pub struct TimingAuditEvent {
    pub verb: String,
    /// HLC physical time, epoch milliseconds.
    pub physical_time_ms: i64,
    /// The event's row anchor (a drawer id for capture/encodeComplete; the
    /// estate uuid for the estate-anchored markers). String form — the
    /// engine only needs equality, so it does not depend on a uuid type.
    pub row_id: String,
    /// The marker payload column ("session=<id> rows=<n>") — None for most
    /// mutation events.
    pub reason: Option<String>,
}
