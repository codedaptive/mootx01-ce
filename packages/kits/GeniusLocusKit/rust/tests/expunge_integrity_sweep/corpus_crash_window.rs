// codechi:test rit
//! S1 and S2: with a corpus attached, the sweep remediates a crash-window
//! row and is a no-op on a healthy estate.

use crate::attached_corpus::register_attached;
use genius_locus_kit::ExpungeIntegritySweepResult;
use locus_kit::adjectives::AdjectiveSensitivity;

use super::support::{cap_frame, index_drawer, make_corpus, open_one, NOW, NOW2};

// ---------------------------------------------------------------------------
// S1: crash-window row is detected and remediated
// ---------------------------------------------------------------------------

/// Seeds a crash-window tombstoned row (no audit), registers a Corpus, then
/// runs the sweep. The sweep must detect the row, re-attempt the corpus
/// delete, and seal an expungeOrphan audit. remediated_count == 1.
///
/// Also verifies that the corpus no longer recalls the drawer after the sweep
/// re-attempted the delete.
#[test]
fn s1_sweep_remediates_crash_window_row_with_corpus() {
    let (mut coord, h) = open_one();
    let corpus = make_corpus(&coord, &h);

    // Capture and index into corpus BEFORE seeding the crash window so the
    // corpus has an entry to re-delete.
    let drawer = coord
        .capture(&h, cap_frame("sweep test content for s1"), NOW)
        .expect("capture");
    index_drawer(&corpus, &drawer.id);
    register_attached(&mut coord, &h, corpus.clone());

    // Tombstone the row WITHOUT sealing any audit (crash-window simulation).
    let estate = coord.estate_for(&h).expect("estate");
    let _unsealed = estate
        .expunge(&drawer.id, "crash-window-sim", true, NOW2, false, AdjectiveSensitivity::Secret, false)
        .expect("estate expunge no seal");

    // Verify pre-condition: no tombstone or expungeOrphan audit event yet.
    let trail_before = estate.audit_trail(&drawer.id).expect("audit_trail before");
    let has_expunge_audit = trail_before
        .iter()
        .any(|e| e.verb == "tombstone" || e.verb == "expungeOrphan");
    assert!(
        !has_expunge_audit,
        "crash-window row must have no expunge audit before sweep; got verbs {:?}",
        trail_before.iter().map(|e| &e.verb).collect::<Vec<_>>()
    );

    // Run the sweep. It should find the row, re-attempt corpus delete, and seal.
    let sweep_now = NOW2 + 1;
    let result = coord
        .run_expunge_integrity_sweep(&h, sweep_now)
        .expect("sweep must not fail fatally");

    assert_eq!(
        result.remediated_count, 1,
        "sweep must remediate exactly one crash-window row; got {:?}",
        result
    );
    assert_eq!(
        result.orphaned_count, 0,
        "no rows should remain un-remediated; got {:?}",
        result
    );
    assert!(
        result.per_row_errors.is_empty(),
        "no per-row errors expected; got {:?}",
        result.per_row_errors
    );

    // Verify: audit trail now has exactly one expungeOrphan event.
    let estate = coord.estate_for(&h).expect("estate after sweep");
    let trail_after = estate.audit_trail(&drawer.id).expect("audit_trail after sweep");
    let orphan_count = trail_after.iter().filter(|e| e.verb == "expungeOrphan").count();
    assert_eq!(
        orphan_count, 1,
        "exactly one expungeOrphan audit must exist after sweep; trail verbs: {:?}",
        trail_after.iter().map(|e| &e.verb).collect::<Vec<_>>()
    );

    // Verify: corpus no longer recalls the drawer after the sweep re-deleted it.
    let chunks_after = corpus
        .recall("sweep test content", 10)
        .expect("corpus recall after sweep");
    let vector_survived = chunks_after
        .iter()
        .any(|sc| sc.id == drawer.id);
    assert!(
        !vector_survived,
        "corpus must not recall the drawer after the sweep re-attempted the delete"
    );
}

// ---------------------------------------------------------------------------
// S2: no-op — all tombstoned rows already have audits
// ---------------------------------------------------------------------------

/// After a successful full expunge (which seals the "tombstone" success
/// audit), the sweep must be a no-op: zero remediated, zero orphaned, zero
/// errors. No false remediation on a healthy estate.
#[test]
fn s2_sweep_is_noop_when_all_tombstoned_rows_have_audits() {
    let (mut coord, h) = open_one();

    let corpus = make_corpus(&coord, &h);
    let drawer = coord
        .capture(&h, cap_frame("sweep noop probe"), NOW)
        .expect("capture");
    index_drawer(&corpus, &drawer.id);
    register_attached(&mut coord, &h, corpus);

    // Full expunge via GLK coordinator — seals the "tombstone" success audit.
    coord
        .expunge(&h, &drawer.id, "full expunge for noop test", true, NOW2, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false)
        .expect("expunge");

    // Run the sweep. Must find nothing to remediate.
    let result = coord
        .run_expunge_integrity_sweep(&h, NOW2 + 1)
        .expect("sweep must not fail fatally");

    assert_eq!(
        result,
        ExpungeIntegritySweepResult::default(),
        "sweep must be a no-op when all tombstoned rows have audits; got {:?}",
        result
    );
}
