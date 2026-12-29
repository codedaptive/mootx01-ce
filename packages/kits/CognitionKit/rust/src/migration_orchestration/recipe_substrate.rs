use crate::error::SubstrateError;

use super::{BenchmarkOutcome, CorpusEntry};

/// The three substrate operations a migration recipe sequences.
/// `crate::migration_live::LiveRecipeSubstrate` provides the real estate
/// implementation; the deterministic test fake in `migration_orchestration/tests.rs` exercises the
/// same seam without I/O. The orchestration neither knows nor cares which
/// implementor it receives.
pub trait RecipeSubstrate {
    /// Derive a COW branch for `plan_name`; return its branch id, or a
    /// `SubstrateError` if the substrate write fails.
    fn derive_branch(&mut self, plan_name: &str) -> Result<String, SubstrateError>;

    /// Capture one entry into `branch_id`; return the MINTED drawer id, or a
    /// `SubstrateError` on failure.
    fn capture(
        &mut self,
        branch_id: &str,
        content: &str,
        room: &str,
        lattice_code: &str,
        embedding_model_id: &str,
        sensitivity: i64,
    ) -> Result<String, SubstrateError>;

    /// Benchmark `branch_id` against `corpus`; return the outcome, or a
    /// `SubstrateError` on failure.
    fn benchmark(
        &mut self,
        branch_id: &str,
        corpus: &[CorpusEntry],
    ) -> Result<BenchmarkOutcome, SubstrateError>;

    /// Mark `branch_id` as disqualified, recording `reason` (the text from
    /// `disqualification_reason`). The mark is written and the branch is kept:
    /// this operation never discards a branch. Called once per disqualified plan,
    /// after ranking. Return a `SubstrateError` if the mark cannot be written.
    fn disqualify_branch(&mut self, branch_id: &str, reason: &str) -> Result<(), SubstrateError>;
}
