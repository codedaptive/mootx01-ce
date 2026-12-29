//! The per-branch benchmark re-read of `SelectedOrchestrationLower` after a
//! migration run, and the recall frames it reads with.
use std::collections::HashSet;

use cognition_kit::{migration_ranking::lost_concepts, OriginEntry};
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use neuron_kit::{benchmark_branch, BenchmarkReport as LowerBenchmarkReport};
use uuid::Uuid;

use crate::v2::orchestration::V2OrchestrationFailure;

use super::SelectedOrchestrationLower;

impl<'a> SelectedOrchestrationLower<'a> {
    fn migration_query(content: &str) -> RecallFrame {
        let mut frame = RecallFrame::new(vec![
            Filter::Unconfirmed,
            Filter::ContentMatches(content.to_owned()),
        ]);
        frame.hydration_level = HydrationLevel::Structured;
        frame.ordering = Ordering::ByEventTimeDesc;
        frame
    }

    fn migration_full_frame() -> RecallFrame {
        let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
        frame.hydration_level = HydrationLevel::Full;
        frame.ordering = Ordering::ByEventTimeDesc;
        frame
    }

    /// Re-read each newly minted branch through NeuronKit's public benchmark
    /// lower engine.  The migration core retains overlap/MRR and the C-13
    /// decision but intentionally drops precision, novelty, and the evaluation
    /// instant; this restores those values without parsing a response.
    pub(super) fn migration_reports(
        coordinator: &EstateCoordinator,
        report: &cognition_kit::migration_orchestration::CoreReport,
        origin: &[OriginEntry],
        now_millis: i64,
    ) -> Result<Vec<LowerBenchmarkReport>, V2OrchestrationFailure> {
        let migratable: Vec<_> = origin.iter().filter(|entry| !entry.content.trim().is_empty()).collect();
        let dropped: Vec<_> = origin
            .iter()
            .filter(|entry| entry.content.trim().is_empty())
            .map(|entry| entry.id.clone())
            .collect();
        let mut reports = Vec::with_capacity(report.plan_results.len());
        for plan in &report.plan_results {
            let branch_id = Uuid::parse_str(&plan.branch_id)
                .map_err(|_| V2OrchestrationFailure::LowerUnavailable)?;
            let branch = coordinator
                .branch_handle_for(branch_id)
                .ok_or(V2OrchestrationFailure::LowerUnavailable)?;
            let new_ids: HashSet<_> = branch
                .compare_to_parent(now_millis)
                .new_in_branch
                .into_iter()
                .collect();
            let newly_minted = branch
                .recall_with(Self::migration_full_frame(), now_millis)
                .into_iter()
                .filter(|drawer| new_ids.contains(&drawer.id))
                .collect::<Vec<_>>();
            let mut expected_ids = Vec::with_capacity(migratable.len());
            let mut query_frames = Vec::with_capacity(migratable.len());
            for entry in &migratable {
                let matching: Vec<_> = newly_minted
                    .iter()
                    .filter(|drawer| drawer.content == entry.content)
                    .collect();
                // A duplicate content body cannot be paired to one immutable
                // minted identity by the current lower interface. Refuse before
                // reporting a fabricated MRR correspondence.
                let [drawer] = matching.as_slice() else {
                    return Err(V2OrchestrationFailure::LowerUnavailable);
                };
                expected_ids.push(drawer.id.clone());
                query_frames.push(Self::migration_query(&entry.content));
            }
            let lower = benchmark_branch(branch, &expected_ids, query_frames, now_millis);
            let expected_lost = lost_concepts(&dropped, &lower.not_found_in_branch);
            if plan.lost != expected_lost
                || plan.recall_overlap != lower.recall_overlap
                || plan.mean_reciprocal_rank != lower.mean_reciprocal_rank
            {
                return Err(V2OrchestrationFailure::LowerUnavailable);
            }
            reports.push(lower);
        }
        Ok(reports)
    }
}
