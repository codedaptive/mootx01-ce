// codechi:test rit
// Past 150 lines: its two audit-ordering tests (54 and 65 lines), moved whole.

use crate::attached_corpus::register_attached;
use genius_locus_kit::{VerbDispatchError, VerbError};

use super::support::{cap_frame, index_drawer, make_corpus, make_vector_store, open_one, NOW};

// ---------------------------------------------------------------------------
// E5: happy path — success audit sealed AFTER cross-kit delete (§B-2a ordering)
// ---------------------------------------------------------------------------

/// Verifies the §B-2a audit-seal ordering: after a successful full expunge
/// (storage + cross-kit corpus delete), exactly ONE "tombstone" audit event
/// exists in the substrate and NO "expungeOrphan" event exists.
///
/// If the seal occurred before the vector delete, a step-2 failure would
/// produce a success "tombstone" event while the embedding survived. The
/// parity assertion here proves the success seal fires only after step 2.
///
/// Parity of Swift `expungeSuccessAuditSealedAfterVectorDelete`.
#[test]
fn e5_expunge_success_audit_sealed_after_vector_delete() {
    let (mut coord, h) = open_one();

    let content = "helium neon argon noble gas periodic table element audit ordering";
    let drawer = coord
        .capture(&h, cap_frame(content), NOW)
        .expect("capture");

    let corpus = make_corpus(&coord, &h);
    index_drawer(&corpus, &drawer.id);
    register_attached(&mut coord, &h, corpus.clone());

    // Full expunge — storage + cross-kit delete, both succeed.
    coord
        .expunge(&h, &drawer.id, "audit ordering test", true, NOW, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false)
        .expect("expunge");

    // Substrate audit trail must contain exactly ONE "tombstone" event
    // (the success audit) and NO "expungeOrphan" event.
    let estate = coord
        .estate_for(&h)
        .expect("estate must still be open after expunge");
    let trail = estate
        .audit_trail(&drawer.id)
        .expect("audit_trail must not fail");
    let tombstone_count = trail.iter().filter(|e| e.verb == "tombstone").count();
    let orphan_count = trail.iter().filter(|e| e.verb == "expungeOrphan").count();

    assert_eq!(
        tombstone_count, 1,
        "exactly one 'tombstone' success audit must exist after a successful expunge; got {}",
        tombstone_count
    );
    assert_eq!(
        orphan_count, 0,
        "no 'expungeOrphan' event must exist after a successful expunge; got {}",
        orphan_count
    );

    // Corpus must have no chunks for this drawer (proves cross-kit delete
    // ran; §B-2a ordering verified because success audit exists AND corpus
    // is empty).
    let chunks_after = corpus
        .recall("noble gas argon", 10)
        .expect("recall after expunge");
    let vector_survived = chunks_after
        .iter()
        .any(|sc| sc.id == drawer.id);
    assert!(
        !vector_survived,
        "no corpus chunk must survive after a successful expunge — \
         cross-kit delete ran before the success audit sealed (§B-2a)"
    );
}

// ---------------------------------------------------------------------------
// E6: step-2 fails → orphan audit present, NO success audit, throw fires
// ---------------------------------------------------------------------------

/// When the cross-kit vector delete (step 2) fails, the expunge verb must:
///   1. Throw `VerbError::CrossKitVectorDeleteFailed`.
///   2. Leave an "expungeOrphan" audit event in the substrate.
///   3. Leave NO "tombstone" success audit event.
///   4. Leave the row tombstoned and its content zeroed (storage half done).
///
/// This is the core §B-2a assertion: before this fix, a "tombstone" success
/// event was sealed in step 1 even when step 2 failed — the audit over-reported.
/// After this fix, only the orphan event is sealed on step-2 failure.
///
/// Fault injection: standalone VectorStore without a Corpus triggers the
/// defensive CrossKitVectorDeleteFailed branch.
///
/// Parity of Swift `expungeStep2FailureSealsOrphanAuditNotSuccessAudit`.
#[test]
fn e6_expunge_step2_failure_seals_orphan_audit_not_success_audit() {
    let (mut coord, h) = open_one();

    let drawer = coord
        .capture(&h, cap_frame("orphan audit test"), NOW)
        .expect("capture");

    // Register a standalone VectorStore without a Corpus — this triggers the
    // defensive CrossKitVectorDeleteFailed branch in coordinator.expunge.
    let vs = make_vector_store();
    coord.register_vector_store(&h, vs);

    // Expunge must throw CrossKitVectorDeleteFailed.
    let result = coord.expunge(&h, &drawer.id, "orphan audit probe", true, NOW, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false);
    match &result {
        Err(VerbDispatchError::Verb(VerbError::CrossKitVectorDeleteFailed {
            row_id, ..
        })) => {
            assert_eq!(
                row_id, &drawer.id,
                "CrossKitVectorDeleteFailed must carry the correct row_id"
            );
        }
        other => panic!(
            "expected CrossKitVectorDeleteFailed, got {:?}",
            other
        ),
    }

    // Substrate audit trail must contain ONE "expungeOrphan" event and
    // NO "tombstone" success event. This is the core §B-2a assertion.
    let estate = coord
        .estate_for(&h)
        .expect("estate must still be open after failed expunge");
    let trail = estate
        .audit_trail(&drawer.id)
        .expect("audit_trail must not fail");
    let tombstone_count = trail.iter().filter(|e| e.verb == "tombstone").count();
    let orphan_count = trail.iter().filter(|e| e.verb == "expungeOrphan").count();

    assert_eq!(
        tombstone_count, 0,
        "NO 'tombstone' success audit must exist when step-2 failed; got {}",
        tombstone_count
    );
    assert_eq!(
        orphan_count, 1,
        "exactly one 'expungeOrphan' audit must exist after step-2 failure; got {}",
        orphan_count
    );

    // Row must be tombstoned and content zeroed (storage step 1 succeeded).
    // Use coordinator.all_drawers (public) since Estate.store is pub(crate).
    let all_drawers = coord.all_drawers(&h).expect("all_drawers");
    let row_after = all_drawers.iter().find(|d| d.id == drawer.id);
    assert!(
        row_after.map(|d| d.tombstoned_at.is_some()).unwrap_or(false),
        "row must be tombstoned even when step-2 failed"
    );
    assert_eq!(
        row_after.map(|d| d.content.as_str()).unwrap_or("NOT_FOUND"),
        "",
        "content must be zeroed even when step-2 failed"
    );
}
