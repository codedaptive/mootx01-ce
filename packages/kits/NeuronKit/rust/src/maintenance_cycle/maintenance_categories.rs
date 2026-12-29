// maintenance_cycle/maintenance_categories.rs
//
// The `MaintenanceCategories` struct.

/// Which scan categories one maintenance cycle runs. The three standing
/// signals (`maintenance-daemon`, `decay-sweep`, `by-reference-validity`)
/// each drive one category on their own cadence; the audit-chain monitor,
/// the forbidden-combination scan (invariant I-3), the QID-pending retry and
/// the diary entry run on every cycle regardless.
/// An unselected category is handed an empty input to the decision core, so
/// it neither counts nor emits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaintenanceCategories {
    /// Tombstoned drawers past the expunge grace window.
    pub tombstone: bool,
    /// Active drawers past the decay window.
    pub decay: bool,
    /// LearnedReference rows whose source drift is at or above threshold.
    pub by_reference: bool,
}
