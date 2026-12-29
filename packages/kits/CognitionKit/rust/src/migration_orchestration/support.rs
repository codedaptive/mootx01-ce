//! Test setup for migration_orchestration: the fake and failing substrates and the plan and origin builders.
//! The fake mints deterministic ids: "branch-<plan>" and "drawer-<branchID>-<index>".

use super::*;
use crate::error::SubstrateError;
use std::collections::HashSet;

/// Deterministic in-memory substrate. Records every call, including the
/// disqualify seam, so the test asserts the exact orchestration sequence.
pub(super) struct FakeSubstrate {
    pub(super) calls: Vec<String>,
    unrecallable: HashSet<String>,
    /// Branches whose every entry is reported not-found, so the plan that derived
    /// the branch loses all of its concepts.
    lossy_branches: HashSet<String>,
    /// When set, `disqualify_branch` fails, to exercise error propagation.
    pub(super) fail_disqualify: bool,
    capture_count: std::collections::HashMap<String, usize>,
}

impl FakeSubstrate {
    pub(super) fn new(unrecallable: &[&str]) -> Self {
        Self {
            calls: Vec::new(),
            unrecallable: unrecallable.iter().map(|s| s.to_string()).collect(),
            lossy_branches: HashSet::new(),
            fail_disqualify: false,
            capture_count: std::collections::HashMap::new(),
        }
    }

    /// Make every entry of `branch_id` unrecallable.
    pub(super) fn lossy_branch(mut self, branch_id: &str) -> Self {
        self.lossy_branches.insert(branch_id.to_string());
        self
    }
}

impl RecipeSubstrate for FakeSubstrate {
    fn derive_branch(&mut self, plan_name: &str) -> Result<String, SubstrateError> {
        self.calls.push(format!("derive:{}", plan_name));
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
        let n = *self.capture_count.get(branch_id).unwrap_or(&0);
        self.capture_count.insert(branch_id.to_string(), n + 1);
        self.calls
            .push(format!("capture:{}:{}", branch_id, content));
        Ok(format!("drawer-{}-{}", branch_id, n))
    }

    fn benchmark(
        &mut self,
        branch_id: &str,
        corpus: &[CorpusEntry],
    ) -> Result<BenchmarkOutcome, SubstrateError> {
        self.calls.push(format!("benchmark:{}", branch_id));
        let lossy = self.lossy_branches.contains(branch_id);
        let not_found: Vec<String> = corpus
            .iter()
            .filter(|e| lossy || self.unrecallable.contains(&e.content))
            .map(|e| e.id.clone())
            .collect();
        let total = corpus.len();
        let found = total - not_found.len();
        let overlap = if total == 0 {
            0.0
        } else {
            found as f32 / total as f32
        };
        let mrr = if found == 0 { 0.0 } else { 1.0 };
        Ok(BenchmarkOutcome {
            recall_overlap: overlap,
            mean_reciprocal_rank: mrr,
            not_found,
        })
    }

    fn disqualify_branch(&mut self, branch_id: &str, reason: &str) -> Result<(), SubstrateError> {
        self.calls.push(format!("disqualify:{}:{}", branch_id, reason));
        if self.fail_disqualify {
            return Err(SubstrateError::new("disqualify_branch", "marker write refused"));
        }
        Ok(())
    }
}

pub(super) fn plan(name: &str, room: &str, code: &str) -> PlanInput {
    PlanInput {
        name: name.into(),
        room: room.into(),
        lattice_code: code.into(),
        embedding_model_id: "test-v1".into(),
        sensitivity: 0,
    }
}

pub(super) fn origin(pairs: &[(&str, &str)]) -> Vec<OriginEntry> {
    pairs
        .iter()
        .map(|(id, content)| OriginEntry {
            id: id.to_string(),
            content: content.to_string(),
        })
        .collect()
}

/// A substrate that fails its first `derive_branch` — to prove the
/// fallible seam propagates a substrate failure (not a panic).
pub(super) struct FailingSubstrate;
impl RecipeSubstrate for FailingSubstrate {
    fn derive_branch(&mut self, _plan_name: &str) -> Result<String, SubstrateError> {
        Err(SubstrateError::new("derive_branch", "estate offline"))
    }
    fn capture(
        &mut self,
        _b: &str,
        _c: &str,
        _r: &str,
        _l: &str,
        _e: &str,
        _s: i64,
    ) -> Result<String, SubstrateError> {
        unreachable!("derive fails first")
    }
    fn benchmark(
        &mut self,
        _b: &str,
        _c: &[CorpusEntry],
    ) -> Result<BenchmarkOutcome, SubstrateError> {
        unreachable!("derive fails first")
    }
    fn disqualify_branch(&mut self, _b: &str, _r: &str) -> Result<(), SubstrateError> {
        unreachable!("derive fails first")
    }
}
