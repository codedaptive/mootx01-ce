// codechi:test zit
//! Replay settlement: an R@1 filing is not settled by a withdrawn R@10, and a tombstoned
//! exact replay settles with no write.

use crate::s241_proposal_filing_tests::stored_label;
use super::super::support::{NOW, WITHDRAWN_RAW, PROPOSED_RAW, LIVE_RAW, LEGACY_REPLAY, BACKENDS, open, never_suppress, seed_on_pair, contradiction_tunnels, describe};
use super::support::{SWIFT_REPLAY_TWO, swift_request};

/// Replay is an exact match on the selection's replay identity. A withdrawn R@10 with
/// another replay identity settles nothing for an R@1 filing, which files beside it.
#[test]
fn r1_request_is_not_settled_by_stored_r10_withdrawal() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let withdrawn = stored_label("tier2:negation_asymmetry@10", SWIFT_REPLAY_TWO);
        seed_on_pair(&fixture, &withdrawn, WITHDRAWN_RAW, false);
        let selected = swift_request(&fixture, LEGACY_REPLAY, never_suppress);
        let outcome = fixture.store.atomic_file_conflict_proposal(&selected, NOW + 1).unwrap();
        if describe(&outcome) != "created" {
            failures.push(format!("{backend:?}: R@1 files past a withdrawn R@10, got {}", describe(&outcome)));
        }
        let rows = contradiction_tunnels(&fixture);
        if rows.len() != 2 || !rows.iter().any(|tunnel| tunnel.label == withdrawn) {
            failures.push(format!("{backend:?}: the new edge must sit beside the withdrawn R@10 row"));
        }
    }
    assert!(failures.is_empty(), "R@1 replay mismatches:\n{}", failures.join("\n"));
}

/// A tombstoned exact replay settles with no write, whatever its lifecycle. The count
/// comes from `contradiction_tunnels`, which keeps tombstoned rows.
#[test]
fn tombstoned_exact_replay_settles_with_no_write() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        for raw in [LIVE_RAW, PROPOSED_RAW, WITHDRAWN_RAW] {
            let fixture = open(backend);
            let selected = swift_request(&fixture, LEGACY_REPLAY, never_suppress);
            let label = stored_label(&selected.label, LEGACY_REPLAY);
            seed_on_pair(&fixture, &label, raw, true);
            let outcome = fixture.store.atomic_file_conflict_proposal(&selected, NOW + 1).unwrap();
            if describe(&outcome) != "settled" {
                failures.push(format!("{backend:?} raw {raw}: a tombstoned exact replay must settle, got {}", describe(&outcome)));
            }
            if contradiction_tunnels(&fixture).len() != 1 {
                failures.push(format!("{backend:?} raw {raw}: a tombstoned exact replay must write nothing"));
            }
        }
    }
    assert!(failures.is_empty(), "tombstoned exact replay mismatches:\n{}", failures.join("\n"));
}
