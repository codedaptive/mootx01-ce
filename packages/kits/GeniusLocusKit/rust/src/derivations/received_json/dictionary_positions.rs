//! `dictionary_positions`: the map positions of every received document.

use super::{Document, Step};

/// Every dictionary position of every received document, as wire keys: the
/// one list. A map field added to a received type, at any depth, is added here.
pub(crate) fn dictionary_positions(document: Document) -> Vec<Vec<Step>> {
    use Step::{AnyKey, Index, Key};
    match document {
        // DerivationResult.coverage (DerivationCoverage).covered_ranges_by_shape.
        Document::Envelope => vec![vec![Key("coverage"), Key("coveredRangesByShape")]],
        // Fact objects: see the `Vec<serde_json::Value>` impl.
        Document::Facts => vec![],
        // ReceivedCanonicalFacts.canonical_values, and each value's
        // CanonicalFactValue.template_payload (FactTemplatePayload).fields.
        Document::CanonicalFacts => vec![vec![Key("canonicalValues")],
            vec![Key("canonicalValues"), AnyKey, Key("template_payload"), Key("fields")]],
        // LatticeScoreResult has no map field.
        Document::LatticeScore => vec![],
        // Element 1 is the selections map; each value is a DerivationCoverage.
        Document::RoutingSelections => vec![vec![Index(1)], vec![Index(1), AnyKey, Key("coveredRangesByShape")]],
        // (catalog, ids, SourceByteRange): no map.
        Document::TemplateSelection => vec![],
    }
}
