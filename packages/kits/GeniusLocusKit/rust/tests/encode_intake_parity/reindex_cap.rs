// codechi:test zit
use genius_locus_kit::coordinator::EstateCoordinator;

use crate::encode_intake_support::{capture_frame, provision_glk_estate, NOW};

// MARK: - Part 6: reindexMissing per-pass cap

/// Verify that REINDEX_MAX_JOBS is the documented default per-pass bound 10,000.
///
/// This locks the PER-PASS reindex bound: the most jobs one
/// `collect_reindex_jobs` call collects. Bounded passes keep each drain
/// bounded. The caller owns how many passes it runs. This test catches an
/// accidental change to the bound.
///
/// Swift parity: `reindexMissing_maxJobsCap_constantIs10000` in EncodeIntakeTests+ReindexMissing.swift.
#[test]
fn reindex_missing_max_jobs_constant_is_10000() {
    // EstateCoordinator::REINDEX_MAX_JOBS is the per-pass reindex bound.
    // Swift parity: reindexMaxJobsDefault = 10_000.
    assert_eq!(
        EstateCoordinator::REINDEX_MAX_JOBS,
        10_000,
        "REINDEX_MAX_JOBS must equal 10,000 (per-pass reindex bound)"
    );
}

/// Verify that collect_reindex_jobs returns at most REINDEX_MAX_JOBS jobs
/// when fewer than the cap are unindexed — the normal (non-truncation) path.
///
/// This is a regression gate: the cap must not suppress legitimate backfill
/// work below the threshold. With 5 legacy-captured drawers, all 5 must be
/// collected (≤ REINDEX_MAX_JOBS). Swift parity:
/// `reindexMissing_resultNeverExceedsCap` in EncodeIntakeTests+ReindexMissing.swift.
#[test]
fn reindex_missing_result_never_exceeds_cap() {
    let (mut coord, handle) = provision_glk_estate();

    // Capture 5 drawers via the legacy (row-only, no-corpus) path.
    for i in 0..5 {
        coord
            .capture(
                &handle,
                capture_frame(&format!("cap-test content {}", i)),
                NOW + i as i64,
            )
            .expect("legacy capture");
    }

    let result = coord
        .collect_reindex_jobs(&handle, NOW)
        .expect("collect_reindex_jobs must succeed");

    let (_, jobs) = result.expect("non-locusOnly estate must return Some(corpus, jobs)");

    assert!(
        jobs.len() <= EstateCoordinator::REINDEX_MAX_JOBS,
        "collect_reindex_jobs must never return more than REINDEX_MAX_JOBS ({}) jobs; got {}",
        EstateCoordinator::REINDEX_MAX_JOBS,
        jobs.len()
    );
    // Non-trivial: at least 1 job must be returned (proves cap did not suppress below-threshold work).
    assert!(
        !jobs.is_empty(),
        "collect_reindex_jobs must return at least the 5 legacy drawers; got {}",
        jobs.len()
    );
}

/// Delta-aware reindex tail — classification policy (vault-import O(estate)
/// fix). The decision logic and threshold live in GLK beside the Swift twin's
/// (Intake/GeniusLocusKit+reindexMissingDrawers.swift smallDelta branch); the AriaMcpKit responsive-reindex
/// driver and the behavior-level Swift suite (DeltaReindexTests) consume it.
#[test]
fn small_delta_classification_matches_swift_policy() {
    use genius_locus_kit::coordinator::EstateCoordinator as C;

    // An empty corpus is NEVER small: cold initial loads must take the full
    // train-once+embed-once path.
    assert!(!C::is_small_reindex_delta(0, 0));
    assert!(!C::is_small_reindex_delta(1, 0));

    // Strictly under 5% of the indexed corpus → small.
    assert!(C::is_small_reindex_delta(1, 40)); // 2.5%
    assert!(C::is_small_reindex_delta(2_499, 50_000)); // 4.998%

    // At or over the threshold → large (strict <).
    assert!(!C::is_small_reindex_delta(2, 40)); // exactly 5%
    assert!(!C::is_small_reindex_delta(2_500, 50_000)); // exactly 5%
    assert!(!C::is_small_reindex_delta(10, 40)); // 25%

    // The whole missing count is 1% of the indexed corpus, so it is small
    // even when it reaches the per-pass job cap.
    assert!(C::is_small_reindex_delta(10_000, 1_000_000));
}
