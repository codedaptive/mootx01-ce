// maintenance_cycle/maintenance_categories_impl.rs
//
// Inherent impl of `MaintenanceCategories`.

use super::MaintenanceCategories;

impl MaintenanceCategories {
    /// Every category — what `pump` and `run_cycle` run.
    pub const ALL: Self = Self { tombstone: true, decay: true, by_reference: true };
    /// Only the tombstone category (the `maintenance-daemon` signal).
    pub const TOMBSTONE: Self = Self { tombstone: true, decay: false, by_reference: false };
    /// Only the decay category (the `decay-sweep` signal).
    pub const DECAY: Self = Self { tombstone: false, decay: true, by_reference: false };
    /// Only the by-reference category (the `by-reference-validity` signal).
    pub const BY_REFERENCE: Self = Self { tombstone: false, decay: false, by_reference: true };
}
