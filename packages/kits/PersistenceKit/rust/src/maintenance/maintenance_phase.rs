//! MaintenancePhase: the maintenance operation's phases.

/// The maintenance operation's phases, in execution order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaintenancePhase {
    /// Quiescence and disk-capacity verification; before/after baselines.
    Preflight,
    /// `PRAGMA wal_checkpoint(TRUNCATE)` — flush and truncate the WAL.
    WalCheckpoint,
    /// `VACUUM` — rewrite the database, returning freelist pages to the
    /// filesystem. Atomic at the SQLite level: cancellation is honoured
    /// BETWEEN phases, never mid-VACUUM.
    Vacuum,
    /// Post-operation introspection (page counts, file sizes, report).
    Introspection,
}
