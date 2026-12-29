use cognition_kit::{
    BenchmarkOutcome, CorpusEntry, OriginEntry, PlanInput, RecipeSubstrate, SubstrateError,
};

// MARK: - Helpers: FakeSubstrate for MigrationBenchmark

/// Deterministic in-memory substrate for migration_benchmark tests.
pub(crate) struct FakeSubstrate;

impl RecipeSubstrate for FakeSubstrate {
    fn derive_branch(&mut self, plan_name: &str) -> Result<String, SubstrateError> {
        Ok(format!("branch-{}", plan_name))
    }

    fn capture(
        &mut self,
        branch_id: &str,
        content: &str,
        _room: &str,
        _lattice_code: &str,
        _embedding_model_id: &str,
        _sensitivity: i64,
    ) -> Result<String, SubstrateError> {
        Ok(format!("drawer-{}-{}", branch_id, content.len()))
    }

    fn benchmark(
        &mut self,
        _branch_id: &str,
        corpus: &[CorpusEntry],
    ) -> Result<BenchmarkOutcome, SubstrateError> {
        let total = corpus.len();
        Ok(BenchmarkOutcome {
            recall_overlap: if total == 0 { 0.0 } else { 1.0 },
            mean_reciprocal_rank: if total == 0 { 0.0 } else { 1.0 },
            not_found: vec![],
        })
    }

    /// No-op: this fixture never produces a disqualified plan, so the marker
    /// seam is never reached with a lossy branch.
    fn disqualify_branch(&mut self, _branch_id: &str, _reason: &str) -> Result<(), SubstrateError> {
        Ok(())
    }
}

pub(crate) fn plan(name: &str) -> PlanInput {
    PlanInput {
        name: name.to_string(),
        room: "study".to_string(),
        lattice_code: "000".to_string(),
        embedding_model_id: "test-v1".to_string(),
        sensitivity: 0,
    }
}

pub(crate) fn origin(contents: &[&str]) -> Vec<OriginEntry> {
    contents
        .iter()
        .enumerate()
        .map(|(i, c)| OriginEntry {
            id: format!("entry-{}", i),
            content: c.to_string(),
        })
        .collect()
}

/// The `now` the MigrationBenchmark gate passes, in epoch MILLISECONDS. The
/// recipe-run `ts` must be this value divided by 1000, which is 1_700_000_000.0.
pub(crate) const MIGRATION_NOW_MS: i64 = 1_700_000_000_000;
