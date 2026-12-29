// novel_token_cache/pool_tag.rs — pool_tag, the uppercase Penn-style tag of a word class.

use crate::word_class::WordClass;

// ─── WordClass → Penn tag ────────────────────────────────────────────────────

/// The uppercase Penn-style tag string for the pool wire format (cookbook §2.3).
/// `Noun`→`"NOUN"`, `Verb`→`"VERB"`, `Other`→`"OTHER"`.
pub fn pool_tag(wc: WordClass) -> &'static str {
    match wc {
        WordClass::Noun => "NOUN",
        WordClass::Verb => "VERB",
        WordClass::Other => "OTHER",
    }
}
