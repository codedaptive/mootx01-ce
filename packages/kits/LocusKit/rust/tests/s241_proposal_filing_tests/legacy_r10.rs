// codechi:test zut
//! A withdrawn R@10 does not settle R@1, in either direction.

use super::support::{NOW, WITHDRAWN_RAW, stored_label, BACKENDS, open, request_for, seed_on_pair, contradiction_tunnels, describe};

/// R@1 and R@10 share a prefix. A withdrawn R@10 does not settle an R@1 filing, in
/// either direction: the later selection files past the earlier withdrawal, and the
/// earlier selection still settles on its own identity.
#[test]
fn legacy_r10_stored_does_not_settle_r1() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let stored_r10 = open(backend);
        let r10 = request_for(&stored_r10, "evidence-10");
        seed_on_pair(&stored_r10, "tun-r10", &stored_label(&r10.label, &r10.replay_identity), WITHDRAWN_RAW);
        let r1 = request_for(&stored_r10, "evidence-1");
        let answer = stored_r10.store.atomic_file_conflict_proposal(&r1, NOW + 1).unwrap();
        if describe(&answer) != "created" {
            failures.push(format!("{backend:?}: R@1 files past a withdrawn R@10, got {}", describe(&answer)));
        }

        let stored_r1 = open(backend);
        let r1 = request_for(&stored_r1, "evidence-1");
        seed_on_pair(&stored_r1, "tun-r1", &stored_label(&r1.label, &r1.replay_identity), WITHDRAWN_RAW);
        let r10 = request_for(&stored_r1, "evidence-10");
        let answer = stored_r1.store.atomic_file_conflict_proposal(&r10, NOW + 1).unwrap();
        if describe(&answer) != "created" {
            failures.push(format!("{backend:?}: R@10 files past a withdrawn R@1, got {}", describe(&answer)));
        }
        let earlier = stored_r1.store.atomic_file_conflict_proposal(&r1, NOW + 2).unwrap();
        if describe(&earlier) != "settled" {
            failures.push(format!("{backend:?}: R@1 settles on its own withdrawal, got {}", describe(&earlier)));
        }
        if contradiction_tunnels(&stored_r1).len() != 2 {
            failures.push(format!("{backend:?}: expected the withdrawn edge and one new proposal"));
        }
    }
    assert!(failures.is_empty(), "R@1 and R@10 mismatches:\n{}", failures.join("\n"));
}
