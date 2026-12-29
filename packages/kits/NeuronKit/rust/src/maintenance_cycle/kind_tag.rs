// maintenance_cycle/kind_tag.rs
//
// The `kind_tag` function.

use crate::maintenance_decision::Category;

/// The proposal-kind tag for a decision category (audit goes through the
/// `other:` escape hatch; a forbidden combination is `disciplineViolation`;
/// decay and tombstone both use `mutateCandidate`).
pub(super) fn kind_tag(category: Category) -> &'static str {
    match category {
        Category::AuditIntegrity => "other:audit_integrity",
        Category::DisciplineViolation => "disciplineViolation",
        Category::Decay => "mutateCandidate",
        Category::Tombstone => "mutateCandidate",
        Category::ByReferenceDrift => "byReferenceDrift",
    }
}
