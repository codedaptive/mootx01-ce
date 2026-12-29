use super::{template_projection, FactTemplateLibrary, FactTemplatePayload};
use crate::{
    CanonicalFactModality, CanonicalFactPolarity, CanonicalFactValue, CanonicalFactValueType, FactAssertionKind,
    FactShapeCatalog,
};

/// The canonical value of `payload` under `library`, `None` when the
/// projection yields no subject, no object or a predicate outside
/// `FactShapeCatalog`. Swift: `FactTemplateProjection.canonical(payload:library:)`.
pub fn template_canonical(payload: FactTemplatePayload, library: &FactTemplateLibrary) -> Option<CanonicalFactValue> {
    let (subject, predicate, object) = template_projection(&payload, library);
    if subject.is_empty() || object.is_empty() {
        return None;
    }
    let shape_id = FactShapeCatalog::shape_for_predicate(&predicate)?.id.into();
    Some(CanonicalFactValue {
        source_attribution_proof: None,
        catalog_id: FactShapeCatalog::CATALOG_ID.into(),
        catalog_digest: FactShapeCatalog::DIGEST.into(),
        shape_id,
        predicate_id: predicate,
        value_type: CanonicalFactValueType::Text,
        normalized_value: object,
        temporal_precision: None,
        assertion_kind: FactAssertionKind::Asserted,
        polarity: CanonicalFactPolarity::Positive,
        modality: CanonicalFactModality::Factual,
        attribution: payload.speaker.clone(),
        payload_version: 3,
        template_payload: Some(payload),
    })
}
