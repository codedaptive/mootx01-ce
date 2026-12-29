// word_class_table/word_class.rs — word_class, a table-first classification against the live table.

use super::global_table;
use crate::word_class::WordClass;

/// Classify a single token table-first against the LIVE process-global table
/// (cookbook §2.1). Verb set before noun set; novel tokens (table miss) are
/// classified via the deterministic HMM/Viterbi tagger and recorded into the
/// novel-token cache. It reads through the live holder so a post-reduce swap is
/// observed in-session.
pub fn word_class(token: &str) -> WordClass {
    global_table().word_class(token)
}
