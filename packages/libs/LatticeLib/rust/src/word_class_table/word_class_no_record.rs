// word_class_table/word_class_no_record.rs — word_class_no_record, the live-table classification that records nothing.

use super::global_table;
use crate::word_class::WordClass;

/// Classify a single token without recording novel-token results into the pool
/// cache. Reads the LIVE process-global table (same as `word_class`) but omits
/// the `SHARED_NOVEL_CACHE.record` call for novel tokens.
///
/// Used by the FDC anchor-encode path inside `build_encoder_bag_no_record`.
pub fn word_class_no_record(token: &str) -> WordClass {
    global_table().word_class_no_record(token)
}
