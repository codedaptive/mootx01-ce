// codechi:test zut
//! The decline policy receives the request's tier, renewal identity and full labels.
//! `POLICY_CALLS` records only this test's policy calls, so it stays here, not in support.rs.

use std::sync::Mutex;
use super::support::{NOW, WITHDRAWN_RAW, stored_label, BACKENDS, open, request_for, seed_on_pair};

/// Each call's tier, renewal identity and history, for the policy-arguments test.
static POLICY_CALLS: Mutex<Vec<(u8, String, Vec<(Option<u8>, String)>)>> = Mutex::new(Vec::new());

fn record_policy(tier: u8, renewal: &str, history: &[(Option<u8>, String)]) -> bool {
    POLICY_CALLS.lock().unwrap().push((tier, renewal.to_owned(), history.to_vec()));
    false
}

/// The policy receives the request's tier and renewal identity, and each history label
/// in full, replay marker included.
#[test]
fn policy_receives_request_tier_and_renewal_identity() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let mut candidate = request_for(&fixture, "evidence-1");
        let withdrawn = stored_label(&candidate.renewal_identity, "aria-v2:evidence-2");
        seed_on_pair(&fixture, "tun-withdrawn", &withdrawn, WITHDRAWN_RAW);
        POLICY_CALLS.lock().unwrap().clear();
        candidate.decline_suppresses = record_policy;
        fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap();
        let calls = POLICY_CALLS.lock().unwrap().clone();
        let [(tier, renewal, history)] = calls.as_slice() else {
            failures.push(format!("{backend:?}: the policy is consulted once, got {}", calls.len()));
            continue;
        };
        if *tier != 2 {
            failures.push(format!("{backend:?}: the request's tier reaches the policy, got {tier}"));
        }
        if renewal != &candidate.renewal_identity {
            failures.push(format!("{backend:?}: the renewal identity reaches the policy, got {renewal:?}"));
        }
        if !history.iter().any(|(t, l)| *t == Some(2) && l == &withdrawn) {
            failures.push(format!("{backend:?}: the full stored label, marker included, reaches the policy, got {history:?}"));
        }
    }
    assert!(failures.is_empty(), "policy argument mismatches:\n{}", failures.join("\n"));
}
