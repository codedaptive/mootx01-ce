// codechi:test zit
//! g1 and g5: a stale request anywhere in the batch answers its index and files nothing.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use locus_kit::drawer_store::{AtomicConflictProposalBatchOutcome, AtomicConflictProposalRequest, DrawerStore};
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;

use super::support::{
    BACKENDS, NOW, contradiction_tunnels, created, edit_content, open_fixture, request,
    tunnel_between,
};

/// Counts how many times the decline policy runs. A request reaches the policy
/// only when it is fresh and has no replay or live edge, so the count shows
/// whether a later request in a batch was evaluated.
static DECLINE_CALLS: AtomicUsize = AtomicUsize::new(0);

fn counting_never_suppress(_tier: u8, _renewal: &str, _history: &[(Option<u8>, String)]) -> bool {
    DECLINE_CALLS.fetch_add(1, Ordering::SeqCst);
    false
}

/// G1, through the store and through `Estate`: the second request is stale, so the
/// batch answers `Stale { index: 1 }` and writes nothing, not even the first pair.
#[test]
fn g1_stale_second() {
    for backend in BACKENDS {
        let fixture = open_fixture(backend);
        let [a, b, c, d] = &fixture.drawers;
        let batch = [request(a, b, "evidence-1"), request(c, d, "evidence-1")];
        edit_content(&fixture, d);

        assert_eq!(
            <Arc<dyn DrawerStore> as DrawerStore>::atomic_file_conflict_proposals(&fixture.store, &batch, NOW + 1).unwrap(),
            AtomicConflictProposalBatchOutcome::Stale { index: 1 },
            "a stale second request answers Stale at its index on {backend:?}"
        );
        assert!(contradiction_tunnels(&fixture).is_empty(), "the batch must roll back the first pair on {backend:?}");

        let estate = Estate::create(fixture.store.clone(), OwnerCredentials::new("owner"), None).unwrap();
        assert_eq!(
            estate.atomic_file_conflict_proposals(&batch, NOW + 2).unwrap(),
            AtomicConflictProposalBatchOutcome::Stale { index: 1 },
            "Estate forwards the batch and answers the same stale index on {backend:?}"
        );
        assert!(contradiction_tunnels(&fixture).is_empty());
    }
}

/// G5: a stale first request stops evaluation. The second request, fresh on its own,
/// never reaches the decline policy and writes nothing.
#[test]
fn g5_stale_first() {
    for backend in BACKENDS {
        let fixture = open_fixture(backend);
        let [a, b, c, d] = &fixture.drawers;
        let p1 = AtomicConflictProposalRequest { decline_suppresses: counting_never_suppress, ..request(a, b, "evidence-1") };
        let p2 = AtomicConflictProposalRequest { decline_suppresses: counting_never_suppress, ..request(c, d, "evidence-1") };
        edit_content(&fixture, a);

        DECLINE_CALLS.store(0, Ordering::SeqCst);
        assert_eq!(
            fixture.store.atomic_file_conflict_proposals(&[p1, p2], NOW + 1).unwrap(),
            AtomicConflictProposalBatchOutcome::Stale { index: 0 },
            "{backend:?}"
        );
        assert_eq!(DECLINE_CALLS.load(Ordering::SeqCst), 0, "the second request must not be evaluated on {backend:?}");
        assert!(contradiction_tunnels(&fixture).is_empty());

        // Control: the second request alone reaches the decline policy once and files,
        // so the zero above means evaluation stopped, not that the counter is dead.
        let alone = AtomicConflictProposalRequest { decline_suppresses: counting_never_suppress, ..request(c, d, "evidence-1") };
        let outcome = fixture.store.atomic_file_conflict_proposals(&[alone], NOW + 2).unwrap();
        let t2 = tunnel_between(&fixture, c, d);
        assert_eq!(outcome, AtomicConflictProposalBatchOutcome::Filed(vec![created(&t2)]));
        assert_eq!(DECLINE_CALLS.load(Ordering::SeqCst), 1, "a fresh request reaches the decline policy once on {backend:?}");
    }
}
