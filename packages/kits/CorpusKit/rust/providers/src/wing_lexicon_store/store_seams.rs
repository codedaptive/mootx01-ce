//! `WingLexiconStore`'s test seams (feature `test-seams`): the decode and
//! fold-entry counters of the calling thread.

#[cfg(feature = "test-seams")]
use super::checkpoint::COUNTS_DECODES;
#[cfg(feature = "test-seams")]
use super::pair_rollback::FOLD_PAIR_ENTRIES;
use super::WingLexiconStore;

impl WingLexiconStore {
    /// Counts-row checkpoint decodes made on the calling thread so far (test
    /// seam for the one-decode-per-wing cost guard; never reset).
    #[cfg(feature = "test-seams")]
    pub fn counts_decodes_on_this_thread() -> u64 { COUNTS_DECODES.with(|count| count.get()) }
    /// Rollback-record pair entries `fold_mutations` held on the calling thread
    /// so far (test seam for the per-change fold cost guard; never reset).
    #[cfg(feature = "test-seams")]
    pub fn fold_pair_entries_on_this_thread() -> u64 { FOLD_PAIR_ENTRIES.with(|count| count.get()) }
}
