//! `ReconcileReport`: the outcome counts of one resident reconcile cycle.
//!
//! The resident policy is estate-is-authority: when the vault and the estate
//! both changed the same note since the last sync, the estate version is kept
//! and the vault text is not imported (never the reverse). Conflicts and
//! blocked deletions are reported, never silently discarded.

/// The outcome of a resident reconcile cycle. An export cycle includes conflicts
/// and blocked deletions from its inbound drain and any failed-import retry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReconcileReport {
    /// Drawers written or updated by an import, or notes exported by an export cycle.
    /// An export's count does not include drawers synced by its inbound drain.
    pub sync_count: usize,
    /// Conflict events recorded in this cycle; the estate remains authoritative.
    pub conflicts_resolved: usize,
    /// Vault deletion events reported but NOT applied to the estate.
    pub vault_deletions_blocked: usize,
}
