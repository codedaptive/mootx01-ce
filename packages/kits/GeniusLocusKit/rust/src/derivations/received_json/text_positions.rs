//! `text_positions`: the text positions of every received document.

use super::{Document, Step};
use super::position_fields::{under, FACT_TEXTS};

/// Every text position of every received document, as wire keys: string
/// fields that hold free text, which must be a string of any content (rule 5).
/// A string field added to a received type is added here or to
/// `identifier_positions`. The routing body's element 0 is not here: a writer
/// (`exclusion_reason::format_routing`) writes null there for "no exclusion
/// reason", and the grammar parse checks its form.
pub(crate) fn text_positions(document: Document) -> Vec<Vec<Step>> {
    use Step::{AnyIndex, AnyKey, Index, Key};
    match document {
        Document::Envelope => vec![vec![Key("coverage"), Key("reason")]],
        Document::Facts => under(&[AnyIndex], &FACT_TEXTS),
        Document::CanonicalFacts => [
            under(&[Key("facts"), AnyIndex], &FACT_TEXTS),
            under(&[Key("canonicalValues"), AnyKey], &["normalized_value", "attribution"]),
            under(&[Key("canonicalValues"), AnyKey, Key("template_payload")], &["conversationDate", "speaker"]),
            vec![vec![Key("canonicalValues"), AnyKey, Key("template_payload"), Key("fields"), AnyKey]],
            under(&[Key("canonicalValues"), AnyKey, Key("sourceAttributionProof")], &["speaker"]),
        ].concat(),
        Document::LatticeScore => vec![],
        // Each selection's coverage reason.
        Document::RoutingSelections => vec![vec![Index(1), AnyKey, Key("reason")]],
        Document::TemplateSelection => vec![],
    }
}
