// word_class/hmm_tag_with_choice.rs — hmm_tag_with_choice, the novel-token tag under a tagger choice.

use super::{hmm_tag, NovelTokenTaggerChoice, WordClass};

/// Classify a single lowercased token using the specified tagger choice.
///
/// The table fast-path (verb-before-noun, constant time) is NOT included
/// here — this function is the NOVEL-TOKEN tier only, called after a table
/// miss. Use `WordClassTableCache::word_class_with_tagger` for the full
/// table-first → tagger pipeline.
///
/// `NlTagger` falls back to HMM here (no NaturalLanguage framework). Its
/// result can differ from the Apple NLTagger, which the cross-port contract
/// accepts (cookbook §2.2, §8): the cross-port contract for novel tokens is the
/// HMM path.
pub fn hmm_tag_with_choice(lowered: &str, choice: NovelTokenTaggerChoice) -> WordClass {
    match choice {
        NovelTokenTaggerChoice::Hmm => hmm_tag(lowered),
        // NlTagger is Apple-only; fall back to HMM. This case is reachable only
        // for a configuration written elsewhere and read back here
        // (PersistenceKit rejects NlTagger at construction).
        NovelTokenTaggerChoice::NlTagger => hmm_tag(lowered),
    }
}
