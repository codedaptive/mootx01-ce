//! `identifier_positions`: the identifier positions of every received document.

use super::{Document, Step};
use super::position_fields::{under, FACT_IDENTIFIERS};

/// Every identifier position of every received document, as wire keys:
/// string fields a receiver compares as identifiers, and string enums. A
/// string field added to a received type is added here or, when it is text,
/// to `text_positions` (`received_document_position_tests`).
pub(crate) fn identifier_positions(document: Document) -> Vec<Vec<Step>> {
    use Step::{AnyIndex, AnyKey, Index, Key};
    match document {
        Document::Envelope => [
            under(&[], &["resultId", "resultDigest", "producerDeviceId", "packageId", "providerRecipeId",
                "qualityProfileId", "outcome"]),
            under(&[Key("workKey")], &["taskId", "semanticRecipeId", "catalogId", "targetPolicyRevision"]),
            under(&[Key("workKey"), Key("sourceRevision")], &["estateId", "sourceId", "contentDigest", "contextRevision"]),
            under(&[Key("artifactRefs"), AnyIndex], &["artifactId", "kind", "digest"]),
            vec![vec![Key("coverage"), Key("requestedShapeIds"), AnyIndex]],
        ].concat(),
        Document::Facts => under(&[AnyIndex], &FACT_IDENTIFIERS),
        Document::CanonicalFacts => [
            under(&[Key("facts"), AnyIndex], &FACT_IDENTIFIERS),
            under(&[Key("canonicalValues"), AnyKey], &["catalog_id", "catalog_digest", "shape_id", "predicate_id",
                "value_type", "temporal_precision", "assertion_kind", "polarity", "modality"]),
            under(&[Key("canonicalValues"), AnyKey, Key("template_payload")],
                &["template", "variant", "parent", "sourceRowID", "libraryDigest"]),
            under(&[Key("canonicalValues"), AnyKey, Key("sourceAttributionProof")], &["sourceDigest"]),
        ].concat(),
        // Wire keys use the `ID` spelling (`packageID`), not `Id`.
        Document::LatticeScore => [
            under(&[], &["sourceRevision", "packageID", "providerRecipeID", "catalogID", "policyProfileID", "disposition"]),
            under(&[Key("scores"), AnyIndex], &["code", "scoreKind"]),
            vec![vec![Key("coverage"), Key("coveredLabelIDs"), AnyIndex]],
        ].concat(),
        // Each selection's requested shapes. Element 0 is a nested reason (text).
        Document::RoutingSelections => vec![vec![Index(1), AnyKey, Key("requestedShapeIds"), AnyIndex]],
        // The catalog id and the selected template ids.
        Document::TemplateSelection => vec![vec![Index(0)], vec![Index(1), AnyIndex]],
    }
}
