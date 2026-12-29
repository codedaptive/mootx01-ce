//! The migration-run inputs and result mapping of `SelectedOrchestrationLower`:
//! the plan sensitivity and the typed migration data.
use locus_kit::adjectives::AdjectiveSensitivity;
use neuron_kit::BenchmarkReport as LowerBenchmarkReport;
use uuid::Uuid;

use crate::v2::orchestration::{
    V2BenchmarkReport, V2DisqualifiedMigration, V2MigrationData, V2MigrationRanking, V2OrchestrationFailure,
};

use super::SelectedOrchestrationLower;

impl<'a> SelectedOrchestrationLower<'a> {
    pub(super) fn sensitivity(value: Option<&str>) -> Result<i64, V2OrchestrationFailure> {
        match value {
            None | Some("normal") => Ok(AdjectiveSensitivity::Normal.raw_value()),
            Some("elevated") => Ok(AdjectiveSensitivity::Elevated.raw_value()),
            Some("restricted") => Ok(AdjectiveSensitivity::Restricted.raw_value()),
            Some("secret") => Ok(AdjectiveSensitivity::Secret.raw_value()),
            Some(_) => Err(V2OrchestrationFailure::LowerUnavailable),
        }
    }

    pub(super) fn migration_data(
        report: cognition_kit::migration_orchestration::CoreReport,
        reports: Vec<LowerBenchmarkReport>,
    ) -> Result<V2MigrationData, V2OrchestrationFailure> {
        let branch_id_for = |plan_name: &str| {
            report
                .plan_results
                .iter()
                .find(|result| result.name == plan_name)
                .ok_or(V2OrchestrationFailure::LowerUnavailable)
                .and_then(|result| {
                    Uuid::parse_str(&result.branch_id).map_err(|_| V2OrchestrationFailure::LowerUnavailable)
                })
        };
        let rankings = report
            .rankings
            .iter()
            .map(|ranking| {
                Ok(V2MigrationRanking {
                    branch_id: branch_id_for(&ranking.name)?,
                    plan_name: ranking.name.clone(),
                    combined_score: ranking.combined_score as f64,
                    recall_overlap: ranking.recall_overlap as f64,
                    mean_reciprocal_rank: ranking.mean_reciprocal_rank as f64,
                })
            })
            .collect::<Result<Vec<_>, V2OrchestrationFailure>>()?;
        let disqualified = report
            .disqualified
            .iter()
            .map(|disqualified| {
                Ok(V2DisqualifiedMigration {
                    branch_id: branch_id_for(&disqualified.name)?,
                    plan_name: disqualified.name.clone(),
                    lost_concepts: disqualified.lost_concepts.clone(),
                })
            })
            .collect::<Result<Vec<_>, V2OrchestrationFailure>>()?;
        let winner_branch_id = report.winner.as_deref().map(branch_id_for).transpose()?;
        let reports = reports
            .into_iter()
            .map(|report| {
                Ok(V2BenchmarkReport {
                    branch_id: Uuid::parse_str(&report.branch_id)
                        .map_err(|_| V2OrchestrationFailure::LowerUnavailable)?,
                    query_count: report.query_count as u64,
                    recall_overlap: report.recall_overlap as f64,
                    recall_precision: report.recall_precision as f64,
                    mean_reciprocal_rank: report.mean_reciprocal_rank as f64,
                    not_found_in_branch: report.not_found_in_branch,
                    new_in_branch: report.new_in_branch,
                    evaluated_at: neuron_kit::topology_analysis::epoch_to_iso8601(report.evaluated_at),
                })
            })
            .collect::<Result<Vec<_>, V2OrchestrationFailure>>()?;
        Ok(V2MigrationData {
            reports,
            winner_branch_id,
            winner_plan_name: report.winner,
            rankings,
            disqualified,
        })
    }
}
