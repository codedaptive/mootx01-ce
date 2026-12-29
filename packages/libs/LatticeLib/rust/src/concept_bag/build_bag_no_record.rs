// concept_bag/build_bag_no_record.rs — build_bag_no_record, the bag build that records no novel tokens.

use super::{concept_for_bag, ConceptBag};
use crate::lexicon::CanonicalizationLexicon;
use crate::normalizer::normalize;
use crate::stemmer::stem;
use crate::tokenizer::tokenize;
use crate::word_class::WordClass;
use crate::word_class_table::WordClassTableCache;
use std::collections::HashMap;

/// Build the concept bag for `text` without recording novel-token results into
/// the pool cache.
///
/// Identical to `build_bag` except that novel tokens (table misses) classified
/// by `table.word_class_no_record` are NOT accumulated into `SHARED_NOVEL_CACHE`.
/// Use this when `text` is user-supplied memory content that must not leak
/// plaintext tokens into the pool pipeline — specifically the FDC anchor-encode
/// path inside `FdcMatcher::encode_anchor_no_record` and `Fdc::encode_anchor_no_record`,
/// called from `capture_with_mode` in GeniusLocusKit's `intake.rs`.
///
/// The concept bag result is byte-identical to `build_bag`; only the pool
/// accumulation side effect is suppressed.
pub fn build_bag_no_record(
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

        // Step 1 (relaxed — cookbook §3.2): keep nouns/verbs, OR trusted Q-ID concepts.
        let is_qid = bag_concept.map(|c| c.starts_with('Q')).unwrap_or(false);
        let wc = table.word_class_no_record(&token);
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
