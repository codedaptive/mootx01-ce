// novel_token_cache.rs — Novel-token accumulation cache with submit-and-purge cycle
//
// References: cookbook §2.2, §2.3; canonical §3 Step 1.
//
// When a token is not in the static word-class table, the word_class table
// path classifies it via the deterministic HMM/Viterbi tagger (`hmm_tag`) and
// records the result here. The crate builds on every target, macOS included,
// and has no NaturalLanguage binding on any of them: `hmm_tag` is its only
// novel-token path, and its output is byte-identical across ports. The FDC
// conformance fixture (`fdc_conformance.json`) exercises only table-resident
// tokens and is unaffected by this path. The HMM byte-identity
// gate is `tag_conformance.json` / `lattice_conformance_test.rs`.
// The cache flushes to the pool at exactly POOL_SUBMIT_THRESHOLD (50) entries
// and drains; entries below the threshold are kept indefinitely (canonical §3
// Step 1). Flush is fire-and-forget: no retry, never on the hot encode path.
//
// The `submitter` closure is injected so tests can assert the drain without a
// network call. `new_noop` is the explicit test/embedded fallback; the process-
// wide cache is wired to `default_submitter(now)` via `init_shared_cache`,
// which supplies the wall clock (`std::time::SystemTime::now`).
//
// Process-wide singleton: `SHARED_NOVEL_CACHE` is initialized once via
// `OnceLock`. The mutable pending list is guarded by a `Mutex`.
//
// CONFORMANCE NOTE
// The static-table fast path covers all conformance-vector tokens. Novel-token
// recording does not affect the returned `WordClass` and therefore does not
// affect encode/FDC conformance. The accumulation behavior is covered by the
// unit tests in this module.
//
// FILE SIZE: over 150 lines only because of the inline tests.

use std::sync::{Mutex, OnceLock};

#[cfg(test)]
use crate::word_class::WordClass;

mod init_shared_cache;
mod novel_token_cache_impl;
mod pool_entry;
mod pool_entry_impl;
mod pool_submission;
mod pool_submission_impl;
mod pool_tag;
mod submitter;

pub(crate) use init_shared_cache::init_shared_cache;
pub use pool_entry::PoolEntry;
pub use pool_submission::PoolSubmission;
pub use pool_tag::pool_tag;
pub use submitter::Submitter;

// ─── Pool submit threshold ───────────────────────────────────────────────────

/// The novel-token cache flush trigger (cookbook §9). Pinned constant of the
/// encoder contract — do not change without a new table version and
/// conformance-vector regeneration.
pub const POOL_SUBMIT_THRESHOLD: usize = 50;

// ─── HMM/Viterbi tagger version ──────────────────────────────────────────────

/// The HMM/Viterbi model version stamped on pool submissions.
/// HMM is the default novel-token path on all platforms; bump this in both
/// ports when the `HMMTagger` model tables change.
pub const HMM_VITERBI_VERSION: &str = "hmm-viterbi-3";

// ─── NovelTokenCache ──────────────────────────────────────────────────────────

/// The local novel-token accumulation cache with the submit-and-purge cycle
/// (cookbook §2.2). Thread-safe: the mutable pending list is guarded by a
/// `Mutex`. The cache drains when the count reaches
/// `POOL_SUBMIT_THRESHOLD` (50), builds the §2.3 wire payload, and hands it to
/// the injected submitter — fire-and-forget, outside the lock.
pub struct NovelTokenCache {
    pending: Mutex<Vec<PoolEntry>>,
    table_version: String,
    platform: String,
    tagger_version: String,
    submitter: Submitter,
}

// ─── Process-wide singleton ───────────────────────────────────────────────────

/// The process-wide novel-token accumulation cache wired into the fallback path
/// (cookbook §2.2). Stamped with the bundled table version, the platform
/// string, and the tagger version.
///
/// Pool submission is opt-in: the real file-writing submitter
/// (`novel_pool_submitter::default_submitter`) is used ONLY when the
/// `LATTICE_POOL_DIR` environment variable is set to a non-empty path.
/// Without that opt-in the submitter is a no-op so novel tokens are never
/// written in plaintext to the XDG data directory by default. Callers that
/// want the real pool behaviour must set `LATTICE_POOL_DIR` before
/// `init_shared_cache` is called (typically at process start).
///
/// On every target the crate builds for, macOS included:
/// - platform = `"other"` (this crate's tagger is the HMM, never NLTagger)
/// - tagger_version = `HMM_VITERBI_VERSION` (`"hmm-viterbi-3"`)
pub static SHARED_NOVEL_CACHE: OnceLock<NovelTokenCache> = OnceLock::new();

/// Initialize the process-wide cache with an explicit submitter. Used by tests
/// that need to observe drain output without touching the filesystem.
///
/// If the cache is already initialized (OnceLock), this is a no-op.
#[cfg(test)]
#[allow(dead_code)]
pub(crate) fn init_shared_cache_with_submitter(table_version: &str, submitter: Submitter) {
    SHARED_NOVEL_CACHE.get_or_init(|| {
        NovelTokenCache::new(
            table_version,
            "other",
            HMM_VITERBI_VERSION,
            submitter,
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex as StdMutex};

    // ─── PoolEntry ────────────────────────────────────────────────────────────

    #[test]
    fn pool_entry_fields_stored_correctly() {
        let e = PoolEntry::new("running", "VERB");
        assert_eq!(e.token, "running");
        assert_eq!(e.tag, "VERB");
    }

    #[test]
    fn pool_entry_equality() {
        let a = PoolEntry::new("dog", "NOUN");
        let b = PoolEntry::new("dog", "NOUN");
        assert_eq!(a, b);
        let c = PoolEntry::new("cat", "NOUN");
        assert_ne!(a, c);
    }

    // ─── PoolSubmission ───────────────────────────────────────────────────────

    #[test]
    fn pool_submission_fields_stored_correctly() {
        let entries = vec![PoolEntry::new("dog", "NOUN")];
        let s = PoolSubmission::new("v1.0", "other", HMM_VITERBI_VERSION, entries.clone());
        assert_eq!(s.table_version, "v1.0");
        assert_eq!(s.platform, "other");
        assert_eq!(s.tagger_version, HMM_VITERBI_VERSION);
        assert_eq!(s.entries, entries);
    }

    #[test]
    fn pool_submission_json_round_trip_uses_snake_case_keys() {
        // Verifies that the wire format uses snake_case keys (table_version,
        // tagger_version).
        // The tagger_version value is an intentionally fictional fixture —
        // this test checks key names only, not the production version identifier.
        let entries = vec![PoolEntry::new("run", "VERB")];
        let sub = PoolSubmission::new("v1.0", "other", "test-old-version-0", entries);
        let json = serde_json::to_string(&sub).unwrap();
        assert!(json.contains("\"table_version\""), "json must contain table_version key");
        assert!(json.contains("\"tagger_version\""), "json must contain tagger_version key");
        let back: PoolSubmission = serde_json::from_str(&json).unwrap();
        assert_eq!(back.table_version, "v1.0");
    }

    // ─── pool_tag ─────────────────────────────────────────────────────────────

    #[test]
    fn pool_tag_maps_noun_to_uppercase_noun() {
        assert_eq!(pool_tag(WordClass::Noun), "NOUN");
    }

    #[test]
    fn pool_tag_maps_verb_to_uppercase_verb() {
        assert_eq!(pool_tag(WordClass::Verb), "VERB");
    }

    #[test]
    fn pool_tag_maps_other_to_uppercase_other() {
        assert_eq!(pool_tag(WordClass::Other), "OTHER");
    }

    // ─── NovelTokenCache — accumulation below threshold ───────────────────────

    #[test]
    fn cache_count_is_zero_on_init() {
        let cache = NovelTokenCache::new_noop("v1", "other", HMM_VITERBI_VERSION);
        assert_eq!(cache.count(), 0);
    }

    #[test]
    fn cache_accumulates_below_threshold_without_submitting() {
        let submitted: Arc<StdMutex<Vec<PoolSubmission>>> = Arc::new(StdMutex::new(Vec::new()));
        let submitted_clone = submitted.clone();
        let cache = NovelTokenCache::new(
            "v1", "other", HMM_VITERBI_VERSION,
            Box::new(move |s| { submitted_clone.lock().unwrap().push(s); }),
        );
        // Record 49 tokens — one below the threshold.
        for i in 0..49 {
            cache.record(&format!("noveltoken{}", i), WordClass::Other);
        }
        assert_eq!(cache.count(), 49);
        assert_eq!(submitted.lock().unwrap().len(), 0, "no submission before threshold");
    }

    // ─── NovelTokenCache — drain at exactly 50 ────────────────────────────────

    #[test]
    fn cache_drains_at_pool_submit_threshold() {
        let submitted: Arc<StdMutex<Vec<PoolSubmission>>> = Arc::new(StdMutex::new(Vec::new()));
        let submitted_clone = submitted.clone();
        let cache = NovelTokenCache::new(
            "v1.0", "other", HMM_VITERBI_VERSION,
            Box::new(move |s| { submitted_clone.lock().unwrap().push(s); }),
        );
        for i in 0..POOL_SUBMIT_THRESHOLD {
            cache.record(&format!("token{}", i), WordClass::Other);
        }
        // After exactly 50 records: pending is empty (drained), submitter called once.
        assert_eq!(cache.count(), 0, "pending must drain after threshold");
        let subs = submitted.lock().unwrap();
        assert_eq!(subs.len(), 1, "submitter must be called exactly once at threshold");
        assert_eq!(subs[0].entries.len(), POOL_SUBMIT_THRESHOLD);
    }

    #[test]
    fn submission_carries_correct_metadata() {
        let submitted: Arc<StdMutex<Vec<PoolSubmission>>> = Arc::new(StdMutex::new(Vec::new()));
        let submitted_clone = submitted.clone();
        let cache = NovelTokenCache::new(
            "v2.0", "other", HMM_VITERBI_VERSION,
            Box::new(move |s| { submitted_clone.lock().unwrap().push(s); }),
        );
        for i in 0..POOL_SUBMIT_THRESHOLD {
            cache.record(&format!("w{}", i), WordClass::Verb);
        }
        let subs = submitted.lock().unwrap();
        assert_eq!(subs[0].table_version, "v2.0");
        assert_eq!(subs[0].platform, "other");
        assert_eq!(subs[0].tagger_version, HMM_VITERBI_VERSION);
        // Every entry should carry the VERB tag.
        assert!(subs[0].entries.iter().all(|e| e.tag == "VERB"));
    }

    #[test]
    fn cache_resets_and_accumulates_again_after_drain() {
        // After one flush at 50, the cache should accept new entries and flush again.
        let submitted: Arc<StdMutex<Vec<PoolSubmission>>> = Arc::new(StdMutex::new(Vec::new()));
        let submitted_clone = submitted.clone();
        let cache = NovelTokenCache::new(
            "v1", "other", HMM_VITERBI_VERSION,
            Box::new(move |s| { submitted_clone.lock().unwrap().push(s); }),
        );
        for i in 0..POOL_SUBMIT_THRESHOLD {
            cache.record(&format!("batch1_{}", i), WordClass::Noun);
        }
        assert_eq!(submitted.lock().unwrap().len(), 1);
        assert_eq!(cache.count(), 0);
        // Second batch.
        for i in 0..POOL_SUBMIT_THRESHOLD {
            cache.record(&format!("batch2_{}", i), WordClass::Other);
        }
        assert_eq!(submitted.lock().unwrap().len(), 2);
        assert_eq!(cache.count(), 0);
    }

    #[test]
    fn entries_below_threshold_are_preserved_across_records() {
        // Records below threshold persist until the threshold is hit.
        let submitted: Arc<StdMutex<Vec<PoolSubmission>>> = Arc::new(StdMutex::new(Vec::new()));
        let submitted_clone = submitted.clone();
        let cache = NovelTokenCache::new(
            "v1", "other", HMM_VITERBI_VERSION,
            Box::new(move |s| { submitted_clone.lock().unwrap().push(s); }),
        );
        cache.record("alpha", WordClass::Noun);
        cache.record("beta", WordClass::Verb);
        assert_eq!(cache.count(), 2);
        // Fill up to threshold with remaining entries.
        for i in 0..(POOL_SUBMIT_THRESHOLD - 2) {
            cache.record(&format!("filler{}", i), WordClass::Other);
        }
        let subs = submitted.lock().unwrap();
        assert_eq!(subs.len(), 1);
        // The first two entries in the submission must be alpha/beta in order.
        assert_eq!(subs[0].entries[0].token, "alpha");
        assert_eq!(subs[0].entries[0].tag, "NOUN");
        assert_eq!(subs[0].entries[1].token, "beta");
        assert_eq!(subs[0].entries[1].tag, "VERB");
    }

    #[test]
    fn threshold_constant_is_50() {
        // POOL_SUBMIT_THRESHOLD is a pinned encoder-contract constant.
        assert_eq!(POOL_SUBMIT_THRESHOLD, 50);
    }
}
