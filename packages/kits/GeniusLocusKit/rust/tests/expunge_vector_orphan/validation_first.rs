// codechi:test rit
use crate::attached_corpus::register_attached;

use super::support::{cap_frame, index_drawer, make_corpus, open_one, NOW};

// ---------------------------------------------------------------------------
// E7: validation failure — no mutation, no audit (validation-first preserved)
// ---------------------------------------------------------------------------

/// Confirms that validation-before-mutation is preserved (invariant 1):
/// an expunge that fails validation (confirmation=false) leaves the row
/// completely unchanged — no tombstone, no audit event.
///
/// Parity of Swift `expungeValidationFailureLeavesRowAndVectorUntouched`.
#[test]
fn e7_expunge_validation_failure_leaves_row_untouched() {
    let (mut coord, h) = open_one();

    let content = "thorium uranium actinide radioactive element audit validation test";
    let drawer = coord
        .capture(&h, cap_frame(content), NOW)
        .expect("capture");

    let corpus = make_corpus(&coord, &h);
    index_drawer(&corpus, &drawer.id);
    register_attached(&mut coord, &h, corpus.clone());

    // Capture audit trail length before the rejected expunge.
    let estate = coord.estate_for(&h).expect("estate");
    let trail_before = estate.audit_trail(&drawer.id).expect("audit_trail before");
    let count_before = trail_before.len();

    // Expunge with confirmation=false must be rejected at the boundary.
    let result = coord.expunge(&h, &drawer.id, "validation test", false, NOW, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false);
    assert!(
        result.is_err(),
        "expunge with confirmation=false must fail; got Ok"
    );

    // Audit trail must be unchanged — validation fires before any mutation.
    let trail_after = estate.audit_trail(&drawer.id).expect("audit_trail after");
    assert_eq!(
        trail_after.len(),
        count_before,
        "audit trail must not grow when expunge is rejected by validation; \
         before={} after={}",
        count_before,
        trail_after.len()
    );

    // Row must still be active.
    // Use coordinator.all_drawers (public) since Estate.store is pub(crate).
    let all_drawers = coord.all_drawers(&h).expect("all_drawers");
    let row_after = all_drawers.iter().find(|d| d.id == drawer.id);
    assert!(
        row_after.map(|d| d.tombstoned_at.is_none()).unwrap_or(false),
        "row must remain active (not tombstoned) when expunge is rejected"
    );
    assert_eq!(
        row_after.map(|d| d.content.as_str()).unwrap_or("NOT_FOUND"),
        content,
        "row content must be unchanged when expunge is rejected by validation"
    );

    // Corpus must still have the vector (validation fires before cross-kit delete).
    let chunks_after = corpus
        .recall("actinide radioactive", 10)
        .expect("recall after rejected expunge");
    let vector_present = chunks_after
        .iter()
        .any(|sc| sc.id == drawer.id);
    assert!(
        vector_present,
        "corpus vector must survive when expunge is rejected by validation — \
         validation-first preserved"
    );
}
