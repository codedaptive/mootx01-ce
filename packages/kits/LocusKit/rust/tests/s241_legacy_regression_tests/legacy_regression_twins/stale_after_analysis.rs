// codechi:test rit
//! Digest freshness: a drawer change after analysis makes the filing stale, and a stale
//! filing writes nothing.

use persistence_kit::types::TypedValue;
use super::super::support::{NOW, LEGACY_REPLAY, BACKENDS, open, never_suppress, contradiction_tunnels, describe};
use super::support::{swift_request, set_drawer_column};

/// Digest freshness: an `addedBy` change on the source after analysis makes the
/// proposal stale, and a stale filing writes no contradiction.
#[test]
fn added_by_change_after_analysis_is_stale() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let selected = swift_request(&fixture, LEGACY_REPLAY, never_suppress);
        set_drawer_column(&fixture, &fixture.source.id, "addedBy", TypedValue::Text("someone-else".to_owned()));
        let outcome = fixture.store.atomic_file_conflict_proposal(&selected, NOW + 1).unwrap();
        if describe(&outcome) != "stale" {
            failures.push(format!("{backend:?}: an addedBy change on the source must be stale, got {}", describe(&outcome)));
        }
        if !contradiction_tunnels(&fixture).is_empty() {
            failures.push(format!("{backend:?}: a stale filing must write nothing"));
        }
    }
    assert!(failures.is_empty(), "added_by staleness mismatches:\n{}", failures.join("\n"));
}

/// Digest freshness on the target's operational bitmap: a metadata-only change is stale.
#[test]
fn target_operational_bitmap_change_after_analysis_is_stale() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let selected = swift_request(&fixture, LEGACY_REPLAY, never_suppress);
        set_drawer_column(&fixture, &fixture.target.id, "operationalBitmap", TypedValue::Bitmap(1 << 50));
        let outcome = fixture.store.atomic_file_conflict_proposal(&selected, NOW + 1).unwrap();
        if describe(&outcome) != "stale" {
            failures.push(format!("{backend:?}: an operational bitmap change on the target must be stale, got {}", describe(&outcome)));
        }
        if !contradiction_tunnels(&fixture).is_empty() {
            failures.push(format!("{backend:?}: a stale filing must write nothing"));
        }
    }
    assert!(failures.is_empty(), "target bitmap staleness mismatches:\n{}", failures.join("\n"));
}

/// Digest freshness on the subject: a subject set on the target after analysis is stale.
#[test]
fn subject_change_after_analysis_is_stale() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let selected = swift_request(&fixture, LEGACY_REPLAY, never_suppress);
        set_drawer_column(&fixture, &fixture.target.id, "subject", TypedValue::Text("a subject set after analysis".to_owned()));
        let outcome = fixture.store.atomic_file_conflict_proposal(&selected, NOW + 1).unwrap();
        if describe(&outcome) != "stale" {
            failures.push(format!("{backend:?}: a subject change on the target must be stale, got {}", describe(&outcome)));
        }
        if !contradiction_tunnels(&fixture).is_empty() {
            failures.push(format!("{backend:?}: a stale filing must write nothing"));
        }
    }
    assert!(failures.is_empty(), "subject staleness mismatches:\n{}", failures.join("\n"));
}
