// codechi:test zit
//! Atomic filing settles a replay whose lifecycle is withdrawn or undeclared.

use locus_kit::tunnel_operational::TunnelKind;
use super::support::{NOW, UNDECLARED_RAWS, BACKENDS, open_store, seed_pair, request, replay_tunnel, describe};

/// Atomic filing replays a stored contradiction by its renewal identity. A replay
/// whose lifecycle is withdrawn (raw 3) or undeclared (raws 4-7) settles, and no
/// replacement is filed. Runs on both backends.
#[test]
fn atomic_replay_settles_for_undeclared_lifecycle_raws() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        for raw in [3_i64].into_iter().chain(UNDECLARED_RAWS) {
            let open = open_store(backend);
            let (source, target) = seed_pair(&open.store);
            let selected = request(&source, &target);
            open.store.add_tunnel(&replay_tunnel(&selected, raw)).unwrap();

            match open.store.atomic_file_conflict_proposal(&selected, NOW) {
                Ok(outcome) => {
                    if describe(&outcome) != "settled" {
                        failures.push(format!(
                            "{backend:?} raw {raw}: replay must settle, got {}",
                            describe(&outcome)
                        ));
                    }
                }
                Err(error) => failures.push(format!("{backend:?} raw {raw}: filing returned error {error:?}")),
            }
            let contradictions = open
                .store
                .all_tunnels()
                .unwrap()
                .into_iter()
                .filter(|t| t.kind == TunnelKind::Contradicts)
                .count();
            if contradictions != 1 {
                failures.push(format!("{backend:?} raw {raw}: expected 1 contradiction, found {contradictions}"));
            }
        }
    }
    assert!(failures.is_empty(), "atomic replay mismatches:\n{}", failures.join("\n"));
}
