// codechi:test rit
//! Empty identities and out-of-range timestamps are `InvalidContent`, writing nothing.

use std::collections::BTreeMap;
use locus_kit::drawer_store::AtomicConflictProposalOutcome;
use locus_kit::error::LocusKitError;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use super::support::{NOW, Backend, BACKENDS, Fixture, open, request_from, request_with, contradiction_tunnels};

/// The first and last representable instants (years 0001 and 9999), and the first
/// instant past each bound.
const FIRST_MS: i64 = -62_135_596_800_000;
const LAST_MS: i64 = 253_402_300_799_999;
const BEFORE_FIRST_MS: i64 = -62_135_596_800_001;
const AFTER_LAST_MS: i64 = 253_402_300_800_000;
/// Year 0000, the first instant before the representable range. Its ISO form is the one
/// the SQLite reader parses (year 0000 is read, the writer clamps it).
const YEAR_ZERO_MS: i64 = -62_167_219_200_000;
const FAR_FUTURE_MS: i64 = 300_000_000_000_000;

/// The stored `filedAt` past the domain, in the form each backend keeps, and the decoded
/// milliseconds the filer reads back. SQLite keeps `filedAt` as ISO TEXT and parses it on
/// read, and its typed writer clamps, so the out-of-domain value is written as TEXT. InMemory
/// keeps the typed integer as written. Both decode to an out-of-domain instant before the
/// filer sees the row, so both must answer `InvalidContent`.
fn out_of_domain_filed_at(backend: Backend) -> (TypedValue, i64) {
    match backend {
        Backend::Sqlite => (TypedValue::Text("0000-01-01T00:00:00.000Z".to_owned()), YEAR_ZERO_MS),
        Backend::InMemory => (TypedValue::Int(FAR_FUTURE_MS), FAR_FUTURE_MS),
    }
}

/// Sets one column on the fixture's source drawer row.
fn set_source_column(fixture: &Fixture, column: &str, value: TypedValue) {
    let storage = fixture.store.storage().expect("storage must be available");
    let values = BTreeMap::from([(column.to_owned(), value)]);
    let predicate = StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(fixture.source.id.clone()));
    let updated = storage.row_store().update("drawers", values, &predicate).unwrap();
    assert_eq!(updated, 1, "fixture must edit exactly the source drawer");
}

/// A malformed request is `InvalidContent`, not stale: an empty replay or renewal
/// identity, alone or inside a batch, writes nothing.
#[test]
fn legacy_empty_identity_is_invalid_content() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let mut empty_renewal = request_with(&fixture, "aria-v2:evidence-1");
        empty_renewal.renewal_identity = String::new();
        for bad in [request_with(&fixture, ""), empty_renewal] {
            let result = fixture.store.atomic_file_conflict_proposal(&bad, NOW + 1);
            if !matches!(result, Err(LocusKitError::InvalidContent(_))) {
                failures.push(format!("{backend:?}: expected InvalidContent, got {result:?}"));
            }
        }
        if !contradiction_tunnels(&fixture).is_empty() {
            failures.push(format!("{backend:?}: a rejected request must not write"));
        }

        for variant in ["replay", "renewal"] {
            let batched = open(backend);
            let mut invalid = request_with(&batched, "aria-v2:evidence-1");
            if variant == "replay" {
                invalid.replay_identity.clear();
            } else {
                invalid.renewal_identity.clear();
            }
            let batch = [request_with(&batched, "aria-v2:evidence-1"), invalid];
            let result = batched.store.atomic_file_conflict_proposals(&batch, NOW + 1);
            if !matches!(result, Err(LocusKitError::InvalidContent(_))) {
                failures.push(format!("{backend:?}: an empty {variant} identity in the second request must be InvalidContent, got {result:?}"));
            }
            if !contradiction_tunnels(&batched).is_empty() {
                failures.push(format!("{backend:?}: an empty {variant} identity must roll back the valid first request's insert"));
            }
        }
    }
    assert!(failures.is_empty(), "identity validation mismatches:\n{}", failures.join("\n"));
}

/// A `now` outside years 0001 to 9999 is `InvalidContent` before any write, for the
/// single and the batch filer alike. A fresh drawer whose filed time is out of range is
/// `InvalidContent` too, even though its digest matches the row. The first and last
/// representable milliseconds file with their exact stored filed times.
#[test]
fn legacy_unsupported_timestamp_is_invalid_content() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        for now in [AFTER_LAST_MS, BEFORE_FIRST_MS] {
            let fixture = open(backend);
            let candidate = request_with(&fixture, "aria-v2:evidence-1");
            let single = fixture.store.atomic_file_conflict_proposal(&candidate, now);
            if !matches!(single, Err(LocusKitError::InvalidContent(_))) {
                failures.push(format!("{backend:?} now {now}: expected InvalidContent, got {single:?}"));
            }
            let batch = fixture.store.atomic_file_conflict_proposals(std::slice::from_ref(&candidate), now);
            if !matches!(batch, Err(LocusKitError::InvalidContent(_))) {
                failures.push(format!("{backend:?} now {now}: a batch must answer InvalidContent, got {batch:?}"));
            }
            if !contradiction_tunnels(&fixture).is_empty() {
                failures.push(format!("{backend:?} now {now}: an unsupported timestamp must not write"));
            }
        }

        for now in [FIRST_MS, LAST_MS] {
            let fixture = open(backend);
            let outcome = fixture.store.atomic_file_conflict_proposal(&request_with(&fixture, "aria-v2:evidence-1"), now);
            if !matches!(outcome, Ok(AtomicConflictProposalOutcome::Created { .. })) {
                failures.push(format!("{backend:?} now {now}: the boundary millisecond must file, got {outcome:?}"));
            }
            let stamped: Vec<i64> = contradiction_tunnels(&fixture).iter().map(|tunnel| tunnel.filed_at).collect();
            if stamped != vec![now] {
                failures.push(format!("{backend:?} now {now}: the stored filed time must keep the boundary millisecond, got {stamped:?}"));
            }
        }

        let fixture = open(backend);
        let (stored, decoded) = out_of_domain_filed_at(backend);
        let mut far = fixture.source.clone();
        far.filed_at = decoded;
        set_source_column(&fixture, "filedAt", stored);
        let candidate = request_from(&far, &fixture.target, "aria-v2:evidence-1");
        let outcome = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 1);
        if !matches!(outcome, Err(LocusKitError::InvalidContent(_))) {
            failures.push(format!("{backend:?}: a fresh drawer past year 9999 must be InvalidContent, got {outcome:?}"));
        }
        if !contradiction_tunnels(&fixture).is_empty() {
            failures.push(format!("{backend:?}: an invalid fresh row must not write"));
        }
    }
    assert!(failures.is_empty(), "timestamp validation mismatches:\n{}", failures.join("\n"));
}
