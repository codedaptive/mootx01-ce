// concept_bag/build_encoder_bag_with_tagger.rs — build_encoder_bag_with_tagger, the noun and verb bag with an explicit tagger.

use super::{build_bag_with_tagger, ConceptBag};
use crate::lexicon::CanonicalizationLexicon;
use crate::word_class::WordClass;
use crate::word_class_table::WordClassTableCache;

/// Convenience: build a bag with the default encoder keep classes (noun + verb)
/// and an explicit tagger choice.
pub fn build_encoder_bag_with_tagger(
    text: &str,
    lexicon: &CanonicalizationLexicon,
    table: &WordClassTableCache,
    choice: crate::word_class::NovelTokenTaggerChoice,
) -> ConceptBag {
    build_bag_with_tagger(
        text,
        lexicon,
        table,
        &[WordClass::Noun, WordClass::Verb],
        choice,
    )
}
