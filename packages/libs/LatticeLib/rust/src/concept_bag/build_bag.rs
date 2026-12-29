// concept_bag/build_bag.rs — build_bag, the recording Steps 1–3 bag build.

use super::{concept_for_bag, ConceptBag};
use crate::lexicon::CanonicalizationLexicon;
use crate::normalizer::normalize;
use crate::stemmer::stem;
use crate::tokenizer::tokenize;
use crate::word_class::WordClass;
use crate::word_class_table::WordClassTableCache;
use std::collections::HashMap;

/// Build the concept bag for `text` against the pinned lexicon and word-class table.
/// `keep_classes` is the set of word classes Step 1 retains; the encoder keeps
/// nouns and verbs.
pub fn build_bag(
    text: &str,
    lexicon: &CanonicalizationLexicon,
    table: &WordClassTableCache,
    keep_classes: &[WordClass],
) -> ConceptBag {
    let mut bag: ConceptBag = HashMap::new();

    for token in tokenize(text) {
        // Step 2: canonicalize (normalize + stem), then lexicon lookup.
        let key = stem(&normalize(&token));
        if key.is_empty() {
            continue;
        }
        let concept: Option<&str> = lexicon.lookup(&key);
        let bag_concept = concept_for_bag(&token, &key, concept);

        // Step 1 (relaxed — cookbook §3.2): keep nouns/verbs, OR trusted tokens
        // that resolve to a Wikidata Q-ID concept. The Q-ID path recovers
        // named entities the POS tagger mislabels/drops, and it decides
        // membership from the PINNED lexicon (deterministic, identical
        // build+runtime) rather than fragile cross-platform proper-noun tagging.
        let is_qid = bag_concept.map(|c| c.starts_with('Q')).unwrap_or(false);
        let wc = table.word_class(&token);
        if !keep_classes.contains(&wc) && !is_qid {
            continue;
        }

        // Step 3: Accumulate under the bag concept when present; otherwise use
        // the stemmed key (a lexicon miss, or a Q-ID concept the trust policy
        // withholds).
        let bag_key = bag_concept.unwrap_or(&key).to_owned();
        *bag.entry(bag_key).or_insert(0) += 1;
    }

    bag
}
