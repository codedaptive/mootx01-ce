// codechi:test zit
//! A non-replay contradiction at an undeclared raw joins the withdrawal history
//! the decline policy sees. `CAPTURED_HISTORY` records only this test's calls, so it
//! stays here, not in support.rs.

use std::sync::Mutex;
use locus_kit::drawer_store::AtomicConflictProposalRequest;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;
use super::support::{NOW, UNDECLARED_RAWS, BACKENDS, open_store, seed_pair, request, replay_tunnel, describe};

/// The withdrawal history every call to `capture_and_never_suppress` was handed.
static CAPTURED_HISTORY: Mutex<Vec<Vec<(Option<u8>, String)>>> = Mutex::new(Vec::new());

/// The decline policy is a plain `fn`, so it cannot close over a recorder. This one
/// records the history it receives in `CAPTURED_HISTORY` and never suppresses.
/// Only `atomic_filing_treats_non_replay_undeclared_lifecycle_raw_as_withdrawal_history`
/// uses it.
fn capture_and_never_suppress(_tier: u8, _renewal: &str, history: &[(Option<u8>, String)]) -> bool {
    CAPTURED_HISTORY.lock().unwrap().push(history.to_vec());
    false
}

/// The label of the seeded withdrawn contradiction. The `dcp: ` prefix is the tier-1
/// decline prefix, and the label does not end with the replay identity.
const DECLINE_LABEL: &str = "dcp: earlier declined contradiction";

/// Suppresses when the history carries `DECLINE_LABEL` at tier 1.
fn suppress_on_decline_label(_tier: u8, _renewal: &str, history: &[(Option<u8>, String)]) -> bool {
    history.iter().any(|(tier, label)| *tier == Some(1) && label == DECLINE_LABEL)
}

/// A contradiction on the pair at lifecycle `raw` whose label is `DECLINE_LABEL`, so it
/// is not a replay match for the request.
fn non_replay_contradiction(request: &AtomicConflictProposalRequest, raw: i64) -> Tunnel {
    let mut t = replay_tunnel(request, raw);
    t.label = DECLINE_LABEL.to_owned();
    t
}

/// A stored contradiction on the selected pair whose label does not end with the replay
/// identity is not a replay match. At lifecycle raw 3 or an undeclared raw (4-7) it reads
/// as withdrawn, so it joins the withdrawal history that the filer hands to the decline
/// policy, tier 1 for the `dcp: ` prefix. A policy that does not suppress leaves the
/// outcome `Created`, never `Existing`, and the policy receives the tunnel's label. A
/// policy that suppresses on that label settles. Runs on both backends.
#[test]
fn atomic_filing_treats_non_replay_undeclared_lifecycle_raw_as_withdrawal_history() {
    // The fn-pointer policy records into a process-wide history buffer.
    let _guard = crate::serial::global_lock();
    let mut failures = Vec::new();
    for backend in BACKENDS {
        for raw in [3_i64].into_iter().chain(UNDECLARED_RAWS) {
            // A policy that does not suppress: the outcome is `Created`, and the policy
            // has been handed the withdrawn tunnel's label at tier 1.
            let observing = open_store(backend);
            let (source, target) = seed_pair(&observing.store);
            let mut observed = request(&source, &target);
            observed.decline_suppresses = capture_and_never_suppress;
            observing.store.add_tunnel(&non_replay_contradiction(&observed, raw)).unwrap();
            CAPTURED_HISTORY.lock().unwrap().clear();

            match observing.store.atomic_file_conflict_proposal(&observed, NOW) {
                Ok(outcome) => {
                    if describe(&outcome) != "created" {
                        failures.push(format!(
                            "{backend:?} raw {raw}: a non-replay withdrawn tunnel must not replay as existing, got {}",
                            describe(&outcome)
                        ));
                    }
                }
                Err(error) => failures.push(format!("{backend:?} raw {raw}: filing returned error {error:?}")),
            }
            let calls = CAPTURED_HISTORY.lock().unwrap().clone();
            let received = calls
                .first()
                .map(|history| history.iter().any(|(tier, label)| *tier == Some(1) && label == DECLINE_LABEL))
                .unwrap_or(false);
            if calls.len() != 1 || !received {
                failures.push(format!(
                    "{backend:?} raw {raw}: the policy must be consulted once with the label at tier 1, got {calls:?}"
                ));
            }

            // A policy that suppresses on that label settles the pair.
            let suppressing = open_store(backend);
            let (source, target) = seed_pair(&suppressing.store);
            let mut settled_request = request(&source, &target);
            settled_request.decline_suppresses = suppress_on_decline_label;
            suppressing.store.add_tunnel(&non_replay_contradiction(&settled_request, raw)).unwrap();

            match suppressing.store.atomic_file_conflict_proposal(&settled_request, NOW) {
                Ok(outcome) => {
                    if describe(&outcome) != "settled" {
                        failures.push(format!(
                            "{backend:?} raw {raw}: a suppressing policy must settle, got {}",
                            describe(&outcome)
                        ));
                    }
                }
                Err(error) => failures.push(format!("{backend:?} raw {raw}: filing returned error {error:?}")),
            }
            let contradictions = suppressing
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
    assert!(failures.is_empty(), "withdrawal-history mismatches:\n{}", failures.join("\n"));
}
