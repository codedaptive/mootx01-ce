// codechi:test rit
//! Tests for `DreamRunResult::nothing_ran` and `DreamRunResult::record_alpha`.

use super::DreamRunResult;

fn alpha_report() -> neuron_kit::DreamingCycleReport {
    neuron_kit::DreamingCycleReport {
        candidates_considered: 5,
        proposals_emitted: Vec::new(),
        dreamed_tunnel_pairs: vec![
            neuron_kit::DreamTunnelPair { source_drawer_id: "a".to_owned(), target_drawer_id: "b".to_owned() },
            neuron_kit::DreamTunnelPair { source_drawer_id: "c".to_owned(), target_drawer_id: "d".to_owned() },
        ],
        suppressed_duplicates: 4,
        below_threshold: 1,
        candidate_scores: Default::default(),
        reward_by_target: Default::default(),
        diary_entry: neuron_kit::dreaming_cycle::DreamingDiaryEntry {
            agent_name: String::new(), entry: String::new(), topic: String::new(),
            wing: String::new(), room: String::new(),
        },
    }
}

#[test]
fn record_alpha_counts_dreamed_pairs_and_suppressed_duplicates() {
    let mut result = DreamRunResult::nothing_ran();
    result.record_alpha(&alpha_report());
    assert!(result.cycle_ran);
    assert_eq!(result.dreamed_tunnel_pairs, 2);
    assert_eq!(result.suppressed_duplicates, 4);
    assert_eq!(result.proposals_emitted, 0);
    assert_eq!(result.candidates_considered, 5);
    assert!(!result.theta_ran);
    assert_eq!(result.theta_proposals_emitted, 0);
}

#[test]
fn nothing_ran_reports_zero_counts() {
    let result = DreamRunResult::nothing_ran();
    assert!(!result.cycle_ran);
    assert_eq!(result.proposals_emitted, 0);
    assert_eq!(result.candidates_considered, 0);
    assert_eq!(result.dreamed_tunnel_pairs, 0);
    assert_eq!(result.suppressed_duplicates, 0);
    assert!(!result.theta_ran);
    assert_eq!(result.theta_proposals_emitted, 0);
}
