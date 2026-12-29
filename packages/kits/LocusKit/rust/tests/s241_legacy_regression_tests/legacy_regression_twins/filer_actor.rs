// codechi:test zit
//! The filer's fixed actor on the rows it creates.

use locus_kit::drawer_store::AtomicConflictProposalOutcome;
use super::super::support::{NOW, LEGACY_REPLAY, BACKENDS, open, never_suppress, describe};
use super::support::{FILER_ACTOR, swift_request};

/// The filer stamps its fixed actor on the row it creates. The fixture's drawers are
/// added by `test`, and the filing takes no caller actor.
#[test]
fn filer_stamps_fixed_actor_not_caller() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let selected = swift_request(&fixture, LEGACY_REPLAY, never_suppress);
        let outcome = fixture.store.atomic_file_conflict_proposal(&selected, NOW + 1).unwrap();
        let AtomicConflictProposalOutcome::Created { tunnel_id, .. } = &outcome else {
            failures.push(format!("{backend:?}: expected created, got {}", describe(&outcome)));
            continue;
        };
        let tunnel = fixture.store.get_tunnel(tunnel_id).unwrap().expect("the created edge");
        if tunnel.added_by != FILER_ACTOR {
            failures.push(format!("{backend:?}: the filer must stamp {FILER_ACTOR:?}, got {:?}", tunnel.added_by));
        }
    }
    assert!(failures.is_empty(), "filer actor mismatches:\n{}", failures.join("\n"));
}
