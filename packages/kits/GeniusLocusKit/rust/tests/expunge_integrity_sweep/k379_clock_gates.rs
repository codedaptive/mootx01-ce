// codechi:test rit
//! K379 clock gates: the expunge and the sweep stamp the caller's `now` into
//! the removed corpus index-state row.

use crate::attached_corpus::register_attached;
use corpus_kit::CorpusContentEngine;
use locus_kit::adjectives::AdjectiveSensitivity;

use super::support::{cap_frame, index_drawer, make_corpus, open_one, NOW, NOW2};

// ---------------------------------------------------------------------------
// K379 clock gates: the removal path reads no engine clock. The expunge and
// the integrity sweep each call `remove_content(id, now)` with the instant
// their caller supplied, so the removed row's `updated_at_millis` must equal
// that instant. A path that stamps any other instant fails these gates.
// Parity: CorpusKit `k379_clock_gate_remove_content_stamps_the_caller_instant_into_updated_at`.
// ---------------------------------------------------------------------------

/// Expunge instant: distinct from the index instant (NOW) and the original
/// crash-window instant (NOW2), so a path that stamps either one fails.
const K379_EXPUNGE_AT: i64 = NOW + 3_600_000;
/// Sweep instant: distinct from NOW, NOW2 and the S1 sweep instant NOW2 + 1.
const K379_SWEEP_AT: i64 = NOW + 7_200_000;
const _: () = assert!(K379_EXPUNGE_AT != NOW && K379_EXPUNGE_AT != NOW2);
const _: () = assert!(K379_SWEEP_AT != NOW && K379_SWEEP_AT != NOW2 && K379_SWEEP_AT != NOW2 + 1);

/// The corpus index-state row for `id`, or None when the engine holds no row.
fn index_state_row(corpus: &CorpusContentEngine, id: &str) -> Option<corpus_kit::CorpusIndexState> {
    corpus
        .all_index_states()
        .expect("all_index_states")
        .into_iter()
        .find(|s| s.content_id == id)
}

/// The expunge path stamps the instant its caller passed into the removed
/// drawer's corpus index-state row: step 2 calls `remove_content(id, now)`
/// with the expunge's own `now`, not the index clock.
#[test]
fn k379_clock_gate_expunge_stamps_caller_now_on_index_state() {
    let (mut coord, h) = open_one();
    let corpus = make_corpus(&coord, &h);

    let drawer = coord
        .capture(&h, cap_frame("k379 clock gate expunge content"), NOW)
        .expect("capture");
    index_drawer(&corpus, &drawer.id);
    register_attached(&mut coord, &h, corpus.clone());

    let before = index_state_row(&corpus, &drawer.id)
        .expect("indexing must leave an index-state row for the drawer");
    assert!(!before.is_removed(), "the drawer must be live before the expunge");

    coord
        .expunge(
            &h,
            &drawer.id,
            "k379 clock gate expunge",
            true,
            K379_EXPUNGE_AT,
            AdjectiveSensitivity::Elevated,
            false,
        )
        .expect("expunge");

    let after = index_state_row(&corpus, &drawer.id)
        .expect("the index-state row must survive the expunge as a tombstone");
    assert!(
        after.is_removed(),
        "expunge must soft-remove the drawer's index-state row"
    );
    assert_eq!(
        after.updated_at_millis, K379_EXPUNGE_AT,
        "expunge stamped {} into the index-state row, not the caller's instant {K379_EXPUNGE_AT}",
        after.updated_at_millis
    );
}

/// The integrity sweep stamps the instant its caller passed into the
/// remediated row's corpus index-state row: its re-delete calls
/// `remove_content(row_id, now)` with the sweep's own `now`.
///
/// Fixture: the S1 crash window (tombstone without an audit, drawer indexed
/// in the corpus before the crash).
#[test]
fn k379_clock_gate_sweep_stamps_caller_now_on_index_state() {
    let (mut coord, h) = open_one();
    let corpus = make_corpus(&coord, &h);

    let drawer = coord
        .capture(&h, cap_frame("sweep test content for k379 clock gate"), NOW)
        .expect("capture");
    index_drawer(&corpus, &drawer.id);
    register_attached(&mut coord, &h, corpus.clone());

    // Crash window, as S1: the row is tombstoned and no audit is sealed.
    let estate = coord.estate_for(&h).expect("estate");
    let _unsealed = estate
        .expunge(&drawer.id, "crash-window-sim-k379", true, NOW2, false, AdjectiveSensitivity::Secret, false)
        .expect("estate expunge no seal");

    let before = index_state_row(&corpus, &drawer.id)
        .expect("indexing must leave an index-state row for the crash-window drawer");
    assert!(
        !before.is_removed(),
        "the crash-window drawer's index-state row must be live before the sweep"
    );

    let result = coord
        .run_expunge_integrity_sweep(&h, K379_SWEEP_AT)
        .expect("sweep must not fail fatally");
    assert_eq!(
        result.remediated_count, 1,
        "sweep must remediate the crash-window row; got {:?}",
        result
    );

    let after = index_state_row(&corpus, &drawer.id)
        .expect("the index-state row must survive the sweep as a tombstone");
    assert!(
        after.is_removed(),
        "the sweep must soft-remove the drawer's index-state row"
    );
    assert_eq!(
        after.updated_at_millis, K379_SWEEP_AT,
        "sweep stamped {} into the index-state row, not the caller's instant {K379_SWEEP_AT}",
        after.updated_at_millis
    );
}
