// codechi:test rit
//! Tests of the adapter's pure helpers: the confirmation receipt, the filter,
//! the grounding cues and the migration data mapping.
use neuron_kit::BenchmarkReport as LowerBenchmarkReport;
use uuid::Uuid;

use crate::v2::orchestration::{V2DiscardOutcome, V2DiscardOutcomeStatus, V2OrchestrationFailure};

use super::SelectedOrchestrationLower;

#[test]
fn confirmation_receipt_only_declares_verified_cleanup() {
    let winner = Uuid::from_u128(1);
    let discarded = Uuid::from_u128(2);
    let unknown = Uuid::from_u128(3);
    let receipt = SelectedOrchestrationLower::confirmed_data(
        Some(winner),
        vec![
            V2DiscardOutcome { branch_id: winner, status: V2DiscardOutcomeStatus::WinnerSkipped },
            V2DiscardOutcome { branch_id: discarded, status: V2DiscardOutcomeStatus::Discarded },
            V2DiscardOutcome { branch_id: unknown, status: V2DiscardOutcomeStatus::Unknown },
        ],
    );
    assert_eq!(receipt.promoted_branch_id, Some(winner));
    assert_eq!(receipt.discarded_branch_ids, vec![discarded]);
    assert!(receipt.verify().is_ok());
}

#[test]
fn filter_rejects_unknown_values() {
    assert!(matches!(
        SelectedOrchestrationLower::filter(Some("unrecognized")),
        Err(V2OrchestrationFailure::LowerUnavailable)
    ));
}

#[test]
fn grounding_terms_are_distinctive_and_bounded() {
    assert_eq!(
        SelectedOrchestrationLower::grounding_terms("The Q8 model and Q8 signal"),
        vec!["q8", "model", "signal"]
    );
}

#[test]
fn migration_data_keeps_all_lower_benchmark_report_fields() {
    let branch_id = Uuid::from_u128(7);
    let report = cognition_kit::migration_orchestration::CoreReport {
        plan_results: vec![cognition_kit::migration_orchestration::PlanResultCore {
            name: "candidate".to_owned(),
            branch_id: branch_id.to_string(),
            recall_overlap: 0.75,
            mean_reciprocal_rank: 0.5,
            lost: Vec::new(),
        }],
        rankings: vec![cognition_kit::migration_ranking::RankedPlan {
            name: "candidate".to_owned(),
            recall_overlap: 0.75,
            mean_reciprocal_rank: 0.5,
            combined_score: 0.625,
        }],
        disqualified: Vec::new(),
        winner: Some("candidate".to_owned()),
    };
    let data = SelectedOrchestrationLower::migration_data(
        report,
        vec![LowerBenchmarkReport {
            branch_id: branch_id.to_string(),
            query_count: 3,
            recall_overlap: 0.75,
            recall_precision: 0.6,
            mean_reciprocal_rank: 0.5,
            not_found_in_branch: vec!["lost".to_owned()],
            new_in_branch: vec!["new".to_owned()],
            evaluated_at: 0,
        }],
    )
    .expect("valid lower benchmark report");

    assert_eq!(data.reports.len(), 1);
    assert_eq!(data.reports[0].branch_id, branch_id);
    assert_eq!(data.reports[0].query_count, 3);
    assert_eq!(data.reports[0].recall_overlap, 0.75_f32 as f64);
    assert_eq!(data.reports[0].recall_precision, 0.6_f32 as f64);
    assert_eq!(data.reports[0].mean_reciprocal_rank, 0.5_f32 as f64);
    assert_eq!(data.reports[0].not_found_in_branch, vec!["lost"]);
    assert_eq!(data.reports[0].new_in_branch, vec!["new"]);
    assert_eq!(data.reports[0].evaluated_at, "1970-01-01T00:00:00Z");
}
