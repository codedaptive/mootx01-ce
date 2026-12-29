//! `integer_positions`: the integer positions of every received document.

use super::{Document, Step};
use super::position_fields::{coverage_ranges, under, FACT_INTEGERS};

/// Every integer position of every received document, as wire keys. An
/// integer field added to a received type is added here.
pub(crate) fn integer_positions(document: Document) -> Vec<Vec<Step>> {
    use Step::{AnyIndex, AnyKey, Index, Key};
    match document {
        Document::Envelope => [
            vec![vec![Key("createdAt")]],
            under(&[Key("artifactRefs"), AnyIndex], &["contractVersion", "byteCount", "partCount"]),
            coverage_ranges(&[Key("coverage")]),
        ].concat(),
        Document::Facts => under(&[AnyIndex], &FACT_INTEGERS),
        Document::CanonicalFacts => [
            under(&[Key("facts"), AnyIndex], &FACT_INTEGERS),
            under(&[Key("canonicalValues"), AnyKey], &["payload_version"]),
            under(&[Key("canonicalValues"), AnyKey, Key("template_payload")], &["bit"]),
            under(&[Key("canonicalValues"), AnyKey, Key("sourceAttributionProof"), Key("headerSpan")],
                &["start", "end", "startUtf8Byte", "endUtf8Byte"]),
            under(&[Key("canonicalValues"), AnyKey, Key("sourceAttributionProof"), Key("evidenceSpan")],
                &["start", "end", "startUtf8Byte", "endUtf8Byte"]),
        ].concat(),
        Document::LatticeScore => vec![vec![Key("coverage"), Key("requestedLabels")]],
        Document::RoutingSelections => coverage_ranges(&[Index(1), AnyKey]),
        Document::TemplateSelection => under(&[Index(2)], &["start", "end"]),
    }
}
