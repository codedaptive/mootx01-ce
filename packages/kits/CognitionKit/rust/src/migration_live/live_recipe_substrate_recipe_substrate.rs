use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::filter::RecallFrame;
use locus_kit::frames::CaptureFrame;

use crate::error::SubstrateError;
use crate::migration_orchestration::{BenchmarkOutcome, CorpusEntry, RecipeSubstrate};

use super::LiveRecipeSubstrate;

impl RecipeSubstrate for LiveRecipeSubstrate<'_> {
    fn derive_branch(&mut self, plan_name: &str) -> Result<String, SubstrateError> {
        let bid = neuron_kit::branch_ops::derive_branch(self.coord, plan_name, &self.parent, self.now)
            .map_err(|e| SubstrateError::new("derive_branch", format!("{e:?}")))?;
        let key = bid.to_string();
        self.branch_ids.insert(key.clone(), bid);
        self.plan_names.insert(key.clone(), plan_name.to_string());
        Ok(key)
    }

    fn capture(
        &mut self,
        branch_id: &str,
        content: &str,
        room: &str,
        lattice_code: &str,
        embedding_model_id: &str,
        sensitivity: i64,
    ) -> Result<String, SubstrateError> {
        let plan = self.plan_names.get(branch_id).cloned().unwrap_or_default();
        let mut frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            room,
            LatticeAnchor::udc(lattice_code),
            format!("migration-{plan}"),
            embedding_model_id,
        );
        frame.sensitivity = AdjectiveSensitivity::from_raw(sensitivity);
        // derive_branch minted this id on the same adapter, so a missing mapping is an
        // internal invariant violation. It is surfaced as a SubstrateError to keep one
        // error channel.
        let bid = *self.branch_ids.get(branch_id).ok_or_else(|| {
            SubstrateError::new("capture", format!("untracked branch id {branch_id}"))
        })?;
        let branch = self
            .coord
            .branch_handle_for(bid)
            .ok_or_else(|| SubstrateError::new("capture", "branch not in registry"))?;
        branch
            .capture(frame, self.now)
            .map(|d| d.id)
            .map_err(|e| SubstrateError::new("capture", format!("{e:?}")))
    }

    fn benchmark(
        &mut self,
        branch_id: &str,
        corpus: &[CorpusEntry],
    ) -> Result<BenchmarkOutcome, SubstrateError> {
        let bid = *self.branch_ids.get(branch_id).ok_or_else(|| {
            SubstrateError::new("benchmark", format!("untracked branch id {branch_id}"))
        })?;
        let branch = self
            .coord
            .branch_handle_for(bid)
            .ok_or_else(|| SubstrateError::new("benchmark", "branch not in registry"))?;
        let expected_ids: Vec<String> = corpus.iter().map(|c| c.id.clone()).collect();
        // One content-matched recall frame per corpus entry. Frame `i` targets entry
        // `i`'s text, so benchmark_branch pairs expected_ids[i] with found_per_query[i]
        // for MRR. A clean migration puts each concept at rank 1, giving MRR = 1.0.
        let queries: Vec<RecallFrame> = corpus.iter().map(|e| Self::content_query(&e.content)).collect();
        let report = neuron_kit::benchmark_branch(branch, &expected_ids, queries, self.now);
        Ok(BenchmarkOutcome {
            recall_overlap: report.recall_overlap,
            mean_reciprocal_rank: report.mean_reciprocal_rank,
            not_found: report.not_found_in_branch,
        })
    }

    fn disqualify_branch(&mut self, branch_id: &str, reason: &str) -> Result<(), SubstrateError> {
        let bid = *self.branch_ids.get(branch_id).ok_or_else(|| {
            SubstrateError::new("disqualify_branch", format!("untracked branch id {branch_id}"))
        })?;
        self.coord
            .glk_disqualify_branch(bid, reason)
            .map_err(|e| SubstrateError::new("disqualify_branch", format!("{e:?}")))
    }
}
