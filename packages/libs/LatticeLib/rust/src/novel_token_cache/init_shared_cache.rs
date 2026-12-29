// novel_token_cache/init_shared_cache.rs — init_shared_cache, the process-wide cache's one-time setup.

use super::{NovelTokenCache, PoolSubmission, Submitter, HMM_VITERBI_VERSION, SHARED_NOVEL_CACHE};

/// Initialize the process-wide cache.
///
/// Pool submission is opt-in: the real local-file submitter is used only when
/// `LATTICE_POOL_DIR` is set and non-empty; otherwise the no-op submitter is
/// used. Failing open (writing plaintext tokens to the XDG default directory)
/// leaks user text to disk in deployments that never configured a pool endpoint.
/// The no-op is the safe default; the real submitter is the opt-in.
///
/// Must be called once before `word_class` is invoked on novel tokens.
/// The runtime (`fdc_runtime.rs`) calls this when loading the bundled
/// artifacts so the table version is available.
///
/// If called more than once, the second and subsequent calls are no-ops
/// (OnceLock contract).
pub(crate) fn init_shared_cache(table_version: &str) {
    use std::env;
    use crate::novel_pool_submitter::default_submitter;
    SHARED_NOVEL_CACHE.get_or_init(|| {
        // Gate the real submitter on LATTICE_POOL_DIR being explicitly set.
        let submitter: Submitter = if env::var("LATTICE_POOL_DIR")
            .ok()
            .filter(|v| !v.is_empty())
            .is_some()
        {
            // The host edge supplies the wall clock; the submitter only uses this clock.
            default_submitter(std::time::SystemTime::now)
        } else {
            Box::new(|_: PoolSubmission| {}) // no-op: pool not configured
        };
        NovelTokenCache::new(
            table_version,
            "other", // every target, macOS included: the HMM tagger, not NLTagger
            HMM_VITERBI_VERSION,
            submitter,
        )
    });
}
