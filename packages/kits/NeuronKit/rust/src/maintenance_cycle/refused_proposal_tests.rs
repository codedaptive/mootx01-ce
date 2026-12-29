// codechi:test zit
// maintenance_cycle/refused_proposal_tests.rs
//
// Tests that a proposal the sink refuses is retried on the next cycle (B-4),
// using the fakes and helpers of `maintenance_cycle::tests`.

use super::*;
use super::tests::{aged, pending_row, FakeReader, RecordingSink};

// MC-4: a refused decay proposal leaves its key out of proposed_keys (B-4),
// so the next cycle, with the sink accepting, files it.
#[test]
fn mc4_refused_decay_proposal_is_filed_next_cycle() {
    let scan = MaintenanceScan {
        aged_active: vec![aged("d-old", 3_000_000.0)],
        ..MaintenanceScan::default()
    };
    let reader = FakeReader { scan };
    let mut sink = RecordingSink {
        refuse_kinds: vec!["mutateCandidate".to_string()],
        ..RecordingSink::default()
    };
    let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());

    let refused = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");
    assert_eq!(refused.decay_candidates, 1);
    assert!(refused.proposals_emitted.is_empty());
    assert!(sink.proposals.is_empty());
    assert!(!d.daemon_state().proposed_keys.contains(&"decay|d-old".to_string()));

    sink.refuse_kinds.clear();
    let accepted = d.run_cycle(1_300_000.0, &reader, &mut sink).expect("maintenance cycle");
    assert_eq!(accepted.suppressed_duplicates, 0);
    assert_eq!(accepted.proposals_emitted.len(), 1);
    assert_eq!(accepted.proposals_emitted[0].target, "d-old");
    assert_eq!(accepted.proposals_emitted[0].kind, "mutateCandidate");
    assert_eq!(d.daemon_state().proposed_keys, vec!["decay|d-old".to_string()]);
}

// A refused enrichment proposal leaves the unresolved drawer at qid_pending
// (no status write) and the next accepting cycle files it and flips it to
// qid_proposed (4).
#[test]
fn qid_refused_enrichment_proposal_does_not_flip_status() {
    let qid_pending_bit: i64 = 1 << 36;
    let scan = MaintenanceScan {
        qid_pending_drawers: vec![pending_row("row-refused", "", qid_pending_bit)],
        ..MaintenanceScan::default()
    };
    let reader = FakeReader { scan };
    let mut sink = RecordingSink {
        refuse_kinds: vec!["enrichment".to_string()],
        ..RecordingSink::default()
    };
    let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());

    let refused = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");
    assert_eq!(refused.qid_retried, 1);
    assert_eq!(refused.qid_still_pending, 1);
    assert_eq!(refused.qid_proposed, 0);
    assert!(sink.enrichment_updates.is_empty(), "no status flip when the proposal is refused");
    assert!(sink.proposals.is_empty());
    assert!(refused.proposals_emitted.iter().all(|f| f.target != "row-refused"));

    sink.refuse_kinds.clear();
    let accepted = d.run_cycle(1_300_000.0, &reader, &mut sink).expect("maintenance cycle");
    assert_eq!(accepted.qid_proposed, 1);
    assert_eq!(accepted.qid_still_pending, 0);
    assert_eq!(sink.enrichment_updates.len(), 1);
    let (written_id, written_prov) = &sink.enrichment_updates[0];
    assert_eq!(written_id, "row-refused");
    assert_eq!(written_prov & (0x3F << 36), 4 << 36, "bits 36-41 == qid_proposed (4)");
}
