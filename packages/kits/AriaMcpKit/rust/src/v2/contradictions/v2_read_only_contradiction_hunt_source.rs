use super::v2_contradiction_analysis_binding::V2ContradictionAnalysisBinding;
use super::v2_contradiction_finding::V2ContradictionFinding;

/// Read-only adapter for GeniusLocusKit's `TieredContradictionSearch` seam.
/// Its production implementation must calculate the source and evidence
/// digests from strict reads; it must not use a hunter that files tunnels as
/// part of its scan.
pub trait V2ReadOnlyContradictionHuntSource {
    fn hunt(
        &self,
        binding: &V2ContradictionAnalysisBinding,
    ) -> Result<Vec<V2ContradictionFinding>, String>;
}
