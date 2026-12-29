// codechi:test rit
//! Staleness precedes replay, and the exact live replay wins.

use std::collections::BTreeMap;
use locus_kit::drawer_store::AtomicConflictProposalOutcome;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use super::support::{NOW, LIVE_RAW, PROPOSED_RAW, stored_label, BACKENDS, Fixture, open, request_for, seed_on_pair, contradiction_tunnels, describe, set_drawer_column};

/// Sets `tombstonedAt` on one stored tunnel, as a later retraction would.
fn tombstone_tunnel(fixture: &Fixture, id: &str) {
    let storage = fixture.store.storage().expect("storage must be available");
    let values = BTreeMap::from([("tombstonedAt".to_owned(), TypedValue::Timestamp(NOW + 2))]);
    let predicate = StoragePredicate::Eq(Column::new("tunnels", "id"), TypedValue::Text(id.to_owned()));
    let updated = storage.row_store().update("tunnels", values, &predicate).unwrap();
    assert_eq!(updated, 1, "fixture must tombstone exactly the named tunnel");
}

/// Replay is checked after freshness. A stale proposal whose exact replay is live, whose
/// exact replay is superseded, or whose exact replay is tombstoned answers stale, and
/// never settled or existing.
#[test]
fn stale_precedes_replay_and_settlement() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let live = open(backend);
        let live_request = request_for(&live, "evidence-1");
        live.store.atomic_file_conflict_proposal(&live_request, NOW + 1).unwrap();
        set_drawer_column(&live, true, "content", TypedValue::Text("drifted".to_owned()));
        let answer = live.store.atomic_file_conflict_proposal(&live_request, NOW + 1).unwrap();
        if describe(&answer) != "stale" {
            failures.push(format!("{backend:?}: a drifted exact live replay is stale, got {}", describe(&answer)));
        }
        if contradiction_tunnels(&live).len() != 1 {
            failures.push(format!("{backend:?}: the drifted replay writes nothing"));
        }

        let superseded = open(backend);
        let superseded_request = request_for(&superseded, "evidence-1");
        let label = stored_label(&superseded_request.label, &superseded_request.replay_identity);
        seed_on_pair(&superseded, "tun-superseded", &label, 2);
        set_drawer_column(&superseded, false, "subject", TypedValue::Text("drifted".to_owned()));
        let answer = superseded.store.atomic_file_conflict_proposal(&superseded_request, NOW + 1).unwrap();
        if describe(&answer) != "stale" {
            failures.push(format!("{backend:?}: a drifted exact superseded replay is stale, not settled, got {}", describe(&answer)));
        }

        let tombstoned = open(backend);
        let candidate = request_for(&tombstoned, "evidence-1");
        let AtomicConflictProposalOutcome::Created { tunnel_id, .. } = tombstoned.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap() else {
            failures.push(format!("{backend:?}: the first filing must create"));
            continue;
        };
        tombstone_tunnel(&tombstoned, &tunnel_id);
        set_drawer_column(&tombstoned, true, "content", TypedValue::Text("drifted".to_owned()));
        let answer = tombstoned.store.atomic_file_conflict_proposal(&candidate, NOW + 3).unwrap();
        if describe(&answer) != "stale" {
            failures.push(format!("{backend:?}: stale evidence beats a tombstoned replay, got {}", describe(&answer)));
        }
        if contradiction_tunnels(&tombstoned).len() != 1 {
            failures.push(format!("{backend:?}: a stale filing must not write"));
        }
    }
    assert!(failures.is_empty(), "stale-before-replay mismatches:\n{}", failures.join("\n"));
}

/// Between two live edges the exact replay answers existing with its own edge, not the
/// other live edge. A created selection replays as existing with the same tunnel, and a
/// different selection on the same pair while that tunnel is live answers existing with
/// it, adding no tunnel.
#[test]
fn exact_live_replay_wins_over_other_live_edge() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let pair = open(backend);
        let candidate = request_for(&pair, "evidence-1");
        seed_on_pair(&pair, "other-live", "other live edge", LIVE_RAW);
        seed_on_pair(&pair, "exact-replay", &stored_label(&candidate.label, &candidate.replay_identity), PROPOSED_RAW);
        let answer = pair.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap();
        if answer != (AtomicConflictProposalOutcome::Existing { tunnel_id: "exact-replay".to_owned(), lifecycle: "proposed".to_owned() }) {
            failures.push(format!("{backend:?}: the exact replay answers, not the other live edge, got {answer:?}"));
        }

        let fixture = open(backend);
        let first = request_for(&fixture, "evidence-1");
        let AtomicConflictProposalOutcome::Created { tunnel_id, lifecycle } = fixture.store.atomic_file_conflict_proposal(&first, NOW + 1).unwrap() else {
            failures.push(format!("{backend:?}: the first filing must create"));
            continue;
        };
        let replay = fixture.store.atomic_file_conflict_proposal(&first, NOW + 2).unwrap();
        if replay != (AtomicConflictProposalOutcome::Existing { tunnel_id: tunnel_id.clone(), lifecycle: lifecycle.clone() }) {
            failures.push(format!("{backend:?}: the exact replay answers existing with the stored tunnel, got {replay:?}"));
        }
        let other = request_for(&fixture, "evidence-2");
        let live = fixture.store.atomic_file_conflict_proposal(&other, NOW + 3).unwrap();
        if live != (AtomicConflictProposalOutcome::Existing { tunnel_id, lifecycle }) {
            failures.push(format!("{backend:?}: a new selection beside a live edge answers existing with it, got {live:?}"));
        }
        if contradiction_tunnels(&fixture).len() != 1 {
            failures.push(format!("{backend:?}: replays add no tunnel"));
        }
    }
    assert!(failures.is_empty(), "exact live replay mismatches:\n{}", failures.join("\n"));
}
