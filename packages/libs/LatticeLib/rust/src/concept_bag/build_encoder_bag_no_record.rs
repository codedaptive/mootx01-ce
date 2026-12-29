// concept_bag/build_encoder_bag_no_record.rs — build_encoder_bag_no_record, the non-recording noun and verb bag.

use super::{build_bag_no_record, ConceptBag};
use crate::lexicon::CanonicalizationLexicon;
use crate::word_class::WordClass;
use crate::word_class_table::WordClassTableCache;

/// Convenience: build a non-recording bag with the default encoder keep classes
/// (noun + verb).
pub fn build_encoder_bag_no_record(
    text: &str,
    lexicon: &CanonicalizationLexicon,
    table: &WordClassTableCache,
) -> ConceptBag {
    build_bag_no_record(text, lexicon, table, &[WordClass::Noun, WordClass::Verb])
}
