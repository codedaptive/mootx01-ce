// codechi:test zit
//! Withdrawn rows reach the decline policy with their tier, in any endpoint case.
//! The two statics record only this file's policy calls, so they stay here, not in support.rs.

use std::sync::Mutex;
use locus_kit::drawer_store::AtomicConflictProposalOutcome;
use super::support::{NOW, WITHDRAWN_RAW, PROPOSED_RAW, BACKENDS, open, Calls, request_with, seed_edge, seed_on_pair, contradiction_tunnels, describe};

static UNKNOWN_TIER_CALLS: Calls = Mutex::new(Vec::new());
static CANONICAL_CALLS: Calls = Mutex::new(Vec::new());

fn record_unknown_tier(_tier: u8, _renewal: &str, history: &[(Option<u8>, String)]) -> bool {
    UNKNOWN_TIER_CALLS.lock().unwrap().push(history.to_vec());
    false
}

fn record_and_suppress_canonical(_tier: u8, _renewal: &str, history: &[(Option<u8>, String)]) -> bool {
    CANONICAL_CALLS.lock().unwrap().push(history.to_vec());
    true
}

/// Every withdrawn row reaches the decline policy with its label. A label with no
/// known prefix is passed with no tier, and `dcp: `, `tier2:` and `tier3:` map to 1, 2
/// and 3.
#[test]
fn legacy_unknown_tier_history_reaches_the_policy() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        UNKNOWN_TIER_CALLS.lock().unwrap().clear();
        for (label, raw) in [
            ("note with no tier", WITHDRAWN_RAW),
            ("dcp: earlier declined", WITHDRAWN_RAW),
            ("tier2: earlier declined", 2),
            ("tier3: earlier declined", WITHDRAWN_RAW),
        ] {
            seed_on_pair(&fixture, label, raw, false);
        }
        let mut candidate = request_with(&fixture, "aria-v2:evidence-1");
        candidate.decline_suppresses = record_unknown_tier;
        let outcome = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap();
        if describe(&outcome) != "created" {
            failures.push(format!("{backend:?}: the policy allows the filing, got {}", describe(&outcome)));
        }
        let calls = UNKNOWN_TIER_CALLS.lock().unwrap().clone();
        if calls.len() != 1 {
            failures.push(format!("{backend:?}: the policy is consulted once, got {}", calls.len()));
        }
        let history = calls.first().cloned().unwrap_or_default();
        if history.len() != 4 {
            failures.push(format!("{backend:?}: every withdrawn row reaches the policy, got {history:?}"));
        }
        for (tier, label) in [
            (None, "note with no tier"),
            (Some(1), "dcp: earlier declined"),
            (Some(2), "tier2: earlier declined"),
            (Some(3), "tier3: earlier declined"),
        ] {
            if !history.iter().any(|(t, l)| *t == tier && l == label) {
                failures.push(format!("{backend:?}: {label:?} must reach the policy with tier {tier:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "unknown-tier history mismatches:\n{}", failures.join("\n"));
}

/// The same pair in either direction and in any endpoint case is one pair: a live
/// upper-case proposal answers `Existing` with its own edge, and a reversed withdrawn
/// upper-case edge is decline history with its tier.
#[test]
fn legacy_canonical_endpoint_case_finds_the_edge() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let upper = (fixture.source.id.to_uppercase(), fixture.target.id.to_uppercase());
        let seeded = seed_edge(&fixture, "uppercase endpoints", PROPOSED_RAW, false, upper);
        let outcome = fixture.store.atomic_file_conflict_proposal(&request_with(&fixture, "aria-v2:evidence-1"), NOW + 1).unwrap();
        match outcome {
            AtomicConflictProposalOutcome::Existing { tunnel_id, .. } if tunnel_id == seeded => {}
            other => failures.push(format!("{backend:?}: expected existing with the seeded edge, got {other:?}")),
        }
        if contradiction_tunnels(&fixture).len() != 1 {
            failures.push(format!("{backend:?}: the pair must not gain a second edge"));
        }

        let reversed = open(backend);
        let label = "tier3: reversed and upper-case endpoints";
        let reversed_upper = (reversed.target.id.to_uppercase(), reversed.source.id.to_uppercase());
        seed_edge(&reversed, label, WITHDRAWN_RAW, false, reversed_upper);
        CANONICAL_CALLS.lock().unwrap().clear();
        let mut candidate = request_with(&reversed, "aria-v2:evidence-1");
        candidate.decline_suppresses = record_and_suppress_canonical;
        let answer = reversed.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap();
        if describe(&answer) != "settled" {
            failures.push(format!("{backend:?}: the reversed withdrawn edge is decline history, got {}", describe(&answer)));
        }
        let history = CANONICAL_CALLS.lock().unwrap().first().cloned().unwrap_or_default();
        if !history.iter().any(|(tier, l)| *tier == Some(3) && l == label) {
            failures.push(format!("{backend:?}: the policy receives the reversed edge with tier 3, got {history:?}"));
        }
    }
    assert!(failures.is_empty(), "canonical endpoint mismatches:\n{}", failures.join("\n"));
}
