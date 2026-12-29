// codechi:test zit
//! The shared filing vector's cases, on both backends.
//! `FilingVector` and `FilingCase` decode the vector for this test only, so they stay here, not in support.rs.

use locus_kit::drawer_store::{conflict_proposal_digests, AtomicConflictProposalOutcome, AtomicConflictProposalRequest};
use serde::Deserialize;
use super::support::{NOW, stored_label, BACKENDS, open, never_suppress, pair_key, Edge, seed, forward, contradiction_tunnels, describe};

/// The shared filing vector, read by the Rust and the Swift ports.
#[derive(Deserialize)]
struct FilingVector {
    filing_cases: Vec<FilingCase>,
}

#[derive(Deserialize)]
struct FilingCase {
    name: String,
    replay_identity: String,
    renewal_identity: String,
    stored_label: String,
    lifecycle_raw: i64,
    tombstoned_at_ms: Option<String>,
    policy: String,
    expected: String,
}

fn suppress_all(_tier: u8, _renewal: &str, _history: &[(Option<u8>, String)]) -> bool {
    true
}

/// Every filing case in the shared file: one history edge on the pair, one filing,
/// the expected answer, and a write only when the answer is created.
#[test]
fn filing_vectors_match_shared_file() {
    let vector: FilingVector = serde_json::from_str(include_str!("../../../Tests/Conformance/conflict_proposal_v1.json"))
        .expect("shared conflict-proposal vector");
    assert!(!vector.filing_cases.is_empty(), "the vector carries filing cases");
    let mut failures = Vec::new();
    for case in &vector.filing_cases {
        for backend in BACKENDS {
            let fixture = open(backend);
            let tombstone = case.tombstoned_at_ms.as_deref().map(|text| text.parse::<i64>().expect("decimal tombstone"));
            let mut edge = Edge::contradiction("seed", &case.stored_label, case.lifecycle_raw, forward(&fixture));
            edge.tombstoned = tombstone;
            seed(&fixture, edge);

            let (source_digest, evidence_digest) =
                conflict_proposal_digests(&fixture.source, &fixture.target, 2, &case.renewal_identity);
            let candidate = AtomicConflictProposalRequest {
                source_drawer_id: fixture.source.id.clone(),
                target_drawer_id: fixture.target.id.clone(),
                pair_key: pair_key(&fixture.source, &fixture.target),
                tier: 2,
                label: case.renewal_identity.clone(),
                renewal_identity: case.renewal_identity.clone(),
                replay_identity: case.replay_identity.clone(),
                source_digest,
                evidence_digest,
                decline_suppresses: if case.policy == "suppress" { suppress_all } else { never_suppress },
            };
            let outcome = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap();
            let answer = describe(&outcome);
            if answer != case.expected {
                failures.push(format!("{} {backend:?}: expected {}, got {answer}", case.name, case.expected));
            }
            let expected_count = if case.expected == "created" { 2 } else { 1 };
            if contradiction_tunnels(&fixture).len() != expected_count {
                failures.push(format!("{} {backend:?}: expected {expected_count} contradiction edge(s)", case.name));
            }
            if let AtomicConflictProposalOutcome::Created { tunnel_id, .. } = &outcome {
                let created = contradiction_tunnels(&fixture).into_iter().find(|t| &t.id == tunnel_id).expect("the created edge");
                let expected_label = stored_label(&case.renewal_identity, &case.replay_identity);
                if created.label != expected_label {
                    failures.push(format!("{} {backend:?}: stored label {:?}, expected {expected_label:?}", case.name, created.label));
                }
            }
        }
    }
    assert!(failures.is_empty(), "shared filing vector mismatches:\n{}", failures.join("\n"));
}
