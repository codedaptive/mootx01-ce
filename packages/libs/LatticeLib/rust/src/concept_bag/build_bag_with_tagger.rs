// concept_bag/build_bag_with_tagger.rs — build_bag_with_tagger, the bag build with an explicit novel-token tagger.

use super::{concept_for_bag, ConceptBag};
use crate::lexicon::CanonicalizationLexicon;
use crate::normalizer::normalize;
use crate::stemmer::stem;
use crate::tokenizer::tokenize;
use crate::word_class::WordClass;
use crate::word_class_table::WordClassTableCache;
use std::collections::HashMap;

/// Build the concept bag with an explicit novel-token tagger choice.
///
/// Identical to `build_bag` except novel tokens (table misses) are classified
/// via the specified `choice` rather than the implicit HMM default. Thread
/// this from the estate's `novel_token_tagger` field (bridged from
/// `persistence_kit::NovelTokenTaggerChoice` to `word_class::NovelTokenTaggerChoice`)
/// to ensure the bag is built consistently with the estate's indexed content.
///
/// On Rust, `NlTagger` falls back to HMM (NaturalLanguage is not available);
/// see `WordClassTableCache::word_class_with_tagger`.
pub fn build_bag_with_tagger(
    text: &str,
    lexicon: &CanonicalizationLexicon,
    table: &WordClassTableCache,
    keep_classes: &[WordClass],
    choice: crate::word_class::NovelTokenTaggerChoice,
) -> ConceptBag {
    let mut bag: ConceptBag = HashMap::new();
    for token in tokenize(text) {
        let key = stem(&normalize(&token));
        if key.is_empty() {
            continue;
        }
        let concept: Option<&str> = lexicon.lookup(&key);
        let bag_concept = concept_for_bag(&token, &key, concept);
        let is_qid = bag_concept.map(|c| c.starts_with('Q')).unwrap_or(false);
        let wc = table.word_class_with_tagger(&token, choice);
        if !keep_classes.contains(&wc) && !is_qid {
            continue;
        }
        let bag_key = bag_concept.unwrap_or(&key).to_owned();
        *bag.entry(bag_key).or_insert(0) += 1;
    }
    bag
}
