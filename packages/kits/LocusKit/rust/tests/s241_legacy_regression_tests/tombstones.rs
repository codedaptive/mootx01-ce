// codechi:test rit
//! A tombstoned exact replay settles; a tombstoned proposal is not live.

use std::collections::BTreeMap;
use locus_kit::drawer_store::AtomicConflictProposalOutcome;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use crate::s241_proposal_filing_tests::stored_label;
use super::support::{NOW, WITHDRAWN_RAW, PROPOSED_RAW, LIVE_RAW, BACKENDS, Fixture, open, request_with, seed_on_pair, contradiction_tunnels, describe};

/// Sets `tombstonedAt` on one stored tunnel, as a later retraction would.
fn tombstone_tunnel(fixture: &Fixture, id: &str) {
    let storage = fixture.store.storage().expect("storage must be available");
    let values = BTreeMap::from([("tombstonedAt".to_owned(), TypedValue::Timestamp(NOW + 2))]);
    let predicate = StoragePredicate::Eq(Column::new("tunnels", "id"), TypedValue::Text(id.to_owned()));
    let updated = storage.row_store().update("tunnels", values, &predicate).unwrap();
    assert_eq!(updated, 1, "fixture must tombstone exactly the named tunnel");
}

/// A tombstoned exact replay settles with no write, whatever its lifecycle and whatever
/// other live edge the pair holds.
#[test]
fn legacy_tombstoned_exact_replay_is_settled() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        for raw in [LIVE_RAW, PROPOSED_RAW, WITHDRAWN_RAW] {
            let fixture = open(backend);
            let candidate = request_with(&fixture, "aria-v2:evidence-1");
            let label = stored_label(&candidate.label, "aria-v2:evidence-1");
            seed_on_pair(&fixture, &label, raw, true);
            seed_on_pair(&fixture, "unrelated live edge", LIVE_RAW, false);
            let before = contradiction_tunnels(&fixture).len();
            let outcome = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap();
            if describe(&outcome) != "settled" {
                failures.push(format!("{backend:?} raw {raw}: a tombstoned exact replay must settle, got {}", describe(&outcome)));
            }
            if contradiction_tunnels(&fixture).len() != before {
                failures.push(format!("{backend:?} raw {raw}: a tombstoned exact replay must not write"));
            }
        }

        // The filer's own created edge, once tombstoned, is still a replay that settles.
        let fixture = open(backend);
        let candidate = request_with(&fixture, "aria-v2:evidence-1");
        let AtomicConflictProposalOutcome::Created { tunnel_id, .. } = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap() else {
            failures.push(format!("{backend:?}: the first filing must create"));
            continue;
        };
        tombstone_tunnel(&fixture, &tunnel_id);
        let replay = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 3).unwrap();
        if describe(&replay) != "settled" {
            failures.push(format!("{backend:?}: a tombstoned filed replay must settle, got {}", describe(&replay)));
        }
        if contradiction_tunnels(&fixture).len() != 1 {
            failures.push(format!("{backend:?}: a tombstoned filed replay must not write"));
        }
    }
    assert!(failures.is_empty(), "tombstoned exact replay mismatches:\n{}", failures.join("\n"));
}

/// A tombstoned proposal is not a live edge, whether it is a legacy row or a row
/// carrying another selection's marker. The pair files beside it.
#[test]
fn legacy_tombstoned_live_fallback_is_not_existing() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        for case in 0..2 {
            let fixture = open(backend);
            let candidate = request_with(&fixture, "aria-v2:evidence-1");
            let label = if case == 0 {
                "tombstoned proposal".to_owned()
            } else {
                stored_label(&candidate.renewal_identity, "aria-v2:evidence-2")
            };
            seed_on_pair(&fixture, &label, PROPOSED_RAW, true);
            let outcome = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap();
            if describe(&outcome) != "created" {
                failures.push(format!("{backend:?} case {case}: a tombstoned proposed edge is not live, got {}", describe(&outcome)));
            }
            if contradiction_tunnels(&fixture).len() != 2 {
                failures.push(format!("{backend:?} case {case}: expected the new proposal beside the tombstoned one"));
            }
        }
    }
    assert!(failures.is_empty(), "tombstoned live fallback mismatches:\n{}", failures.join("\n"));
}
