// concept_bag/build_encoder_bag.rs — build_encoder_bag, build_bag with the noun and verb keep classes.

use super::{build_bag, ConceptBag};
use crate::lexicon::CanonicalizationLexicon;
use crate::word_class::WordClass;
use crate::word_class_table::WordClassTableCache;

/// Convenience: build a bag with the default encoder keep classes (noun + verb).
pub fn build_encoder_bag(
    text: &str,
    lexicon: &CanonicalizationLexicon,
    table: &WordClassTableCache,
) -> ConceptBag {
    build_bag(text, lexicon, table, &[WordClass::Noun, WordClass::Verb])
}
