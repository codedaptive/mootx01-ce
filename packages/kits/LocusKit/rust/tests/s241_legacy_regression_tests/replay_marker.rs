// codechi:test zit
//! The stored label's replay marker and the exact legacy replay token.

use locus_kit::drawer_store::AtomicConflictProposalOutcome;
use crate::s241_proposal_filing_tests::stored_label;
use super::support::{NOW, WITHDRAWN_RAW, LEGACY_REPLAY, BACKENDS, open, request_with, seed_on_pair, contradiction_tunnels, describe};

const OTHER_LEGACY_REPLAY: &str = "aria-v2:a97f69da29b02afda5f13b69455f52a89e007a8f65fae8ffaee520dd6677440b";

/// Lowercase hex of the UTF-8 bytes, written independently of the filer.
fn hex_text(text: &str) -> String {
    text.bytes().map(|byte| format!("{byte:02x}")).collect()
}

/// A stored label equal to the bare display label carries no replay identity. The
/// stored label of a created edge carries the v1 marker, and its lowercase hex decodes
/// to the replay identity.
#[test]
fn legacy_stored_label_carries_the_replay_marker() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let candidate = request_with(&fixture, "aria-v2:evidence-1");
        let created = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap();
        let AtomicConflictProposalOutcome::Created { tunnel_id, .. } = created else {
            failures.push(format!("{backend:?}: expected created"));
            continue;
        };
        let stored = contradiction_tunnels(&fixture).into_iter().find(|t| t.id == tunnel_id).expect("the created edge");
        let expected = format!("{} [locus-proposal:v1;replay={}]", candidate.label, hex_text("aria-v2:evidence-1"));
        if stored.label != expected {
            failures.push(format!("{backend:?}: stored label {:?}, expected {expected:?}", stored.label));
        }

        let plain = open(backend);
        let bare = request_with(&plain, "aria-v2:evidence-1");
        seed_on_pair(&plain, &bare.renewal_identity, WITHDRAWN_RAW, false);
        let answer = plain.store.atomic_file_conflict_proposal(&bare, NOW + 1).unwrap();
        if describe(&answer) != "created" {
            failures.push(format!("{backend:?}: a bare display label is not a replay, got {}", describe(&answer)));
        }
    }
    assert!(failures.is_empty(), "stored label mismatches:\n{}", failures.join("\n"));
}

/// Only the whole final token is a legacy identity. A glued or prefixed token is not,
/// and a complete token with another identity is not.
#[test]
fn legacy_token_must_be_the_complete_final_token() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        for case in 0..5 {
            let fixture = open(backend);
            let candidate = request_with(&fixture, LEGACY_REPLAY);
            let renewal = candidate.renewal_identity.clone();
            let (name, label, expected) = [
                ("complete legacy token, same identity", format!("{renewal} {LEGACY_REPLAY}"), "settled"),
                ("token glued to the renewal", format!("{renewal}{LEGACY_REPLAY}"), "created"),
                ("token with a prefix character", format!("{renewal} x{LEGACY_REPLAY}"), "created"),
                ("complete legacy token, other identity", format!("{renewal} {OTHER_LEGACY_REPLAY}"), "created"),
                // Design 1.7 accepts `<label> aria-v2:<64hex>` only: a bare identity with no
                // separator is no legacy token, so it is not a replay.
                ("bare replay identity, no separator", LEGACY_REPLAY.to_owned(), "created"),
            ][case]
                .clone();
            seed_on_pair(&fixture, &label, WITHDRAWN_RAW, false);
            let outcome = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap();
            if describe(&outcome) != expected {
                failures.push(format!("{backend:?} {name}: expected {expected}, got {}", describe(&outcome)));
            }
        }
    }
    assert!(failures.is_empty(), "legacy token mismatches:\n{}", failures.join("\n"));
}

/// Replay is exact equality of the parsed marker and of the complete legacy token. A
/// label that merely ends with the replay bytes, or a stored identity that extends,
/// truncates or prefixes the request's, is not a replay.
#[test]
fn legacy_suffix_replay_is_not_an_exact_match() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        for case in 0..5 {
            let fixture = open(backend);
            let renewal = request_with(&fixture, "aria-v2:evidence-1").renewal_identity;
            let (name, label, request_replay) = [
                ("identity extended", stored_label(&renewal, "aria-v2:evidence-1x"), "aria-v2:evidence-1"),
                ("identity truncated", stored_label(&renewal, "aria-v2:evidence-"), "aria-v2:evidence-1"),
                ("identity prefixed", stored_label(&renewal, "zzaria-v2:evidence-1"), "aria-v2:evidence-1"),
                ("request extends the stored identity", stored_label(&renewal, "aria-v2:evidence-1"), "aria-v2:evidence-10"),
                ("marker-free suffix", "observed label aria-v2:evidence-1".to_owned(), "aria-v2:evidence-1"),
            ][case]
                .clone();
            seed_on_pair(&fixture, &label, WITHDRAWN_RAW, false);
            let outcome = fixture.store.atomic_file_conflict_proposal(&request_with(&fixture, request_replay), NOW + 1).unwrap();
            if describe(&outcome) != "created" {
                failures.push(format!("{backend:?} {name}: not an exact replay, got {}", describe(&outcome)));
            }
        }
    }
    assert!(failures.is_empty(), "suffix replay mismatches:\n{}", failures.join("\n"));
}
