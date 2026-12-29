// codechi:test zit
// no_record_accumulation_test.rs — Pool-accumulation non-recording gate.
//
// The shared exclusive lock isolates the SHARED_NOVEL_CACHE count comparison
// from recording tests in the integration-test program. The count can start
// nonzero; encode_anchor_no_record must leave it unchanged.
//
// The invariant: Fdc::encode_anchor_no_record(user_content) must not change
// SHARED_NOVEL_CACHE.count(), because `build_encoder_bag_no_record` calls
// `WordClassTableCache::word_class_no_record` which skips the
// `SHARED_NOVEL_CACHE.record` call for novel tokens.
//
// This is the core security property: user-memory content
// classified at the GLK capture seam (intake.rs `capture_with_mode`) never
// accumulates novel tokens into the pool pipeline, and therefore never
// flushes plaintext tokens to LATTICE_POOL_DIR, even for rejected or
// empty-room captures where classification runs before the write.

use lattice_lib::{Fdc, SHARED_NOVEL_CACHE};

/// Non-recording gate: encode_anchor_no_record must NOT
/// accumulate novel tokens into SHARED_NOVEL_CACHE.
///
/// Text contains tokens that will be novel (not in any shipped word-class
/// table), ensuring the HMM is exercised and its non-recording variant must
/// skip the cache.record call. Under the exclusive lock, the shared cache count
/// must stay at its pre-call value, without concurrent recording interference.
#[test]
fn encode_anchor_no_record_does_not_accumulate_in_shared_cache() {
    // slow: end-to-end product validation (FDC build)
    // The first bundle build re-seeds the live table without a version bump,
    // so it must not happen inside an exclusive guard.
    {
        let _warm = crate::serial::shared_lock();
        let _ = Fdc::is_available();
    }
    let _guard = crate::serial::exclusive_lock();
    if !Fdc::is_available() {
        return;
    }

    // Text with novel tokens: "zorbfdc9x8q7" and "plonkrivate" are not in
    // any shipped word-class table, so the HMM classifies them. The
    // non-recording path must not register those classifications.
    let user_content = "user private secret memo zorbfdc9x8q7 concerning plonkrivate history";

    // The bundle is warm and the exclusive guard excludes recorders and table
    // swaps, so the snapshots isolate this call's effect on the cache.
    let before = SHARED_NOVEL_CACHE.get().map(|c| c.count()).unwrap_or(0);

    _ = Fdc::encode_anchor_no_record(user_content);

    // The exclusive guard still excludes all recorders at the second snapshot.
    let after = SHARED_NOVEL_CACHE.get().map(|c| c.count()).unwrap_or(0);

    assert_eq!(
        after, before,
        "encode_anchor_no_record must not increment SHARED_NOVEL_CACHE (secfix/fdc-pool); \
         before={before} after={after}. If after>before, word_class_no_record is still \
         calling SHARED_NOVEL_CACHE.record — check WordClassTableCache::word_class_no_record \
         in word_class_table/word_class_table_cache_impl.rs."
    );
}
