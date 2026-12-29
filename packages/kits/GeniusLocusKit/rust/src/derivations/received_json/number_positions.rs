//! `number_positions`: the number positions of every received document.

use super::{Document, Step};
use super::position_fields::under;

/// Every number position of every received document, as wire keys: real
/// number fields, which must be a number literal of any form (rule 5). An
/// `f64` field (or a time carried as reference-date seconds) added to a
/// received type is added here.
pub(crate) fn number_positions(document: Document) -> Vec<Vec<Step>> {
    use Step::{AnyIndex, AnyKey, Key};
    match document {
        Document::Facts => vec![vec![AnyIndex, Key("filedAt")]],
        Document::CanonicalFacts => [
            vec![vec![Key("facts"), AnyIndex, Key("filedAt")]],
            under(&[Key("canonicalValues"), AnyKey, Key("template_payload")], &["confidence", "finder_confidence"]),
        ].concat(),
        Document::LatticeScore => vec![vec![Key("scores"), AnyIndex, Key("rawScore")]],
        Document::Envelope | Document::RoutingSelections | Document::TemplateSelection => vec![],
    }
}
