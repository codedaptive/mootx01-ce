// maintenance_decision/audit_verdict.rs
//
// The `AuditVerdict` struct.

/// The audit-chain monitor's pre-computed verdict for this cycle (step 0).
/// The caller runs the GLK verifier and passes the result in; `None`
/// means the audit-check cadence had not elapsed, so no audit decision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuditVerdict {
    pub valid: bool,
    /// Epoch milliseconds of the first broken entry; `None` falls back to
    /// the `"unknown"` stable tag so a break is never lost.
    pub first_broken_at_millis: Option<i64>,
    /// Number of entries `UnifiedAuditLog` rejected at ingress
    /// (content-hash mismatch) while building the snapshot this verdict
    /// is derived from. Ingress rejection means a tampered entry never
    /// reaches the chain walk, so `valid` alone cannot surface tampering;
    /// `decide` step 0 alerts on this count independently of `valid`.
    pub rejected_entry_count: usize,
}
