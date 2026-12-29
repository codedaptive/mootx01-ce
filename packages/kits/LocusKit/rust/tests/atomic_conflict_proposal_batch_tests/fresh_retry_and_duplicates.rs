// codechi:test zit
//! g2-g4: a fresh batch files every pair, a retry finds them existing, and a
//! duplicate pair files once.

use locus_kit::drawer_store::{AtomicConflictProposalBatchOutcome, FiledConflictProposalOutcome};
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelLifecycle;

use super::support::{
    BACKENDS, NOW, PROPOSED, contradiction_tunnels, created, open_fixture, request, tunnel_between,
};

fn existing(tunnel: &Tunnel) -> FiledConflictProposalOutcome {
    FiledConflictProposalOutcome::Existing { tunnel_id: tunnel.id.clone(), lifecycle: PROPOSED.to_owned() }
}

/// G2: two fresh pairs file together, one created tunnel each, in request order.
#[test]
fn g2_all_fresh() {
    for backend in BACKENDS {
        let fixture = open_fixture(backend);
        let [a, b, c, d] = &fixture.drawers;
        let outcome = fixture
            .store
            .atomic_file_conflict_proposals(&[request(a, b, "evidence-1"), request(c, d, "evidence-1")], NOW + 1)
            .unwrap();

        let (t1, t2) = (tunnel_between(&fixture, a, b), tunnel_between(&fixture, c, d));
        assert_eq!(outcome, AtomicConflictProposalBatchOutcome::Filed(vec![created(&t1), created(&t2)]), "{backend:?}");
        assert!(matches!(t1.lifecycle(), TunnelLifecycle::Proposed));
        assert!(matches!(t2.lifecycle(), TunnelLifecycle::Proposed));
        assert_eq!(contradiction_tunnels(&fixture).len(), 2);
    }
}

/// G3: the same batch again replays both selections and writes nothing.
#[test]
fn g3_retry_idempotent() {
    for backend in BACKENDS {
        let fixture = open_fixture(backend);
        let [a, b, c, d] = &fixture.drawers;
        fixture
            .store
            .atomic_file_conflict_proposals(&[request(a, b, "evidence-1"), request(c, d, "evidence-1")], NOW + 1)
            .unwrap();
        let (t1, t2) = (tunnel_between(&fixture, a, b), tunnel_between(&fixture, c, d));

        let retry = fixture
            .store
            .atomic_file_conflict_proposals(&[request(a, b, "evidence-1"), request(c, d, "evidence-1")], NOW + 2)
            .unwrap();
        assert_eq!(retry, AtomicConflictProposalBatchOutcome::Filed(vec![existing(&t1), existing(&t2)]), "{backend:?}");
        assert_eq!(contradiction_tunnels(&fixture).len(), 2, "a replay adds no tunnel on {backend:?}");
    }
}

/// G4: a later request on a pair an earlier request filed answers `Existing`
/// with that tunnel, whether it repeats the selection or names another one. A stale
/// duplicate makes the whole batch stale.
#[test]
fn g4_duplicate_pair() {
    for backend in BACKENDS {
        let same = open_fixture(backend);
        let [a, b, _, _] = &same.drawers;
        let outcome = same
            .store
            .atomic_file_conflict_proposals(&[request(a, b, "evidence-1"), request(a, b, "evidence-1")], NOW + 1)
            .unwrap();
        let t = tunnel_between(&same, a, b);
        assert_eq!(outcome, AtomicConflictProposalBatchOutcome::Filed(vec![created(&t), existing(&t)]), "same selection on {backend:?}");
        assert_eq!(contradiction_tunnels(&same).len(), 1);

        let other = open_fixture(backend);
        let [a, b, _, _] = &other.drawers;
        let outcome = other
            .store
            .atomic_file_conflict_proposals(&[request(a, b, "evidence-1"), request(a, b, "evidence-2")], NOW + 1)
            .unwrap();
        let t = tunnel_between(&other, a, b);
        assert_eq!(outcome, AtomicConflictProposalBatchOutcome::Filed(vec![created(&t), existing(&t)]), "different selection on {backend:?}");
        assert_eq!(contradiction_tunnels(&other).len(), 1);

        let stale = open_fixture(backend);
        let [a, b, _, _] = &stale.drawers;
        let mut bad_duplicate = request(a, b, "evidence-1");
        bad_duplicate.source_digest = "0".repeat(64);
        let outcome = stale
            .store
            .atomic_file_conflict_proposals(&[request(a, b, "evidence-1"), bad_duplicate], NOW + 1)
            .unwrap();
        assert_eq!(outcome, AtomicConflictProposalBatchOutcome::Stale { index: 1 }, "a stale duplicate wins over the replay on {backend:?}");
        assert!(contradiction_tunnels(&stale).is_empty(), "the first request's insert rolls back on {backend:?}");
    }
}
