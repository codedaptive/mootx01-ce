// maintenance_decision/category.rs
//
// The `Category` enum.

/// The scan category a decision came from, so the caller maps it to the
/// right proposal kind + justification. Declaration order is the emission
/// order within a cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    AuditIntegrity,
    DisciplineViolation,
    Decay,
    Tombstone,
    ByReferenceDrift,
}
