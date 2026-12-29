use super::FormalConceptResult;

/// Output of the FormalConcepts recipe.
#[derive(Debug, Clone, PartialEq)]
pub struct FormalConceptsOutput {
    /// Mined concepts with drawer-ID extents, sorted by support descending
    /// (then intent size ascending, then lexicographic intent).
    pub concepts: Vec<FormalConceptResult>,
    /// Number of drawers the context was built from.
    pub drawer_count: usize,
}
