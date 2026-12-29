use super::normalize_date::normalize_date;
use super::normalize_text::normalize_text;
use super::{CanonicalFactInput, CanonicalFactRejection, CanonicalFactValue, CanonicalFactValueType};
use crate::shape_catalog::FactShapeCatalog;

pub struct CanonicalFactNormalizer;

impl CanonicalFactNormalizer {
    pub fn normalize(input: CanonicalFactInput<'_>) -> Result<CanonicalFactValue, CanonicalFactRejection> {
        let predicate = normalize_text(&input.candidate.predicate);
        let raw_value = normalize_text(&input.candidate.object);
        if raw_value.is_empty() {
            return Err(CanonicalFactRejection::EmptyValue);
        }
        let shape = FactShapeCatalog::shape_for_predicate(&predicate)
            .ok_or(CanonicalFactRejection::UnsupportedPredicate)?;

        let (value_type, normalized_value, temporal_precision) = if FactShapeCatalog::is_date_predicate(&predicate) {
            let date = normalize_date(&raw_value).ok_or(CanonicalFactRejection::InvalidCalendarValue)?;
            (CanonicalFactValueType::Date, date.value, Some(date.precision))
        } else {
            (CanonicalFactValueType::Text, raw_value, None)
        };

        Ok(CanonicalFactValue {
            template_payload: None,
            source_attribution_proof: input.candidate.source_attribution_proof.clone(),
            catalog_id: FactShapeCatalog::CATALOG_ID.to_owned(),
            catalog_digest: FactShapeCatalog::DIGEST.to_owned(),
            shape_id: shape.id.to_owned(),
            predicate_id: predicate,
            value_type,
            normalized_value,
            temporal_precision,
            assertion_kind: input.candidate.assertion_kind,
            polarity: input.polarity,
            modality: input.modality,
            attribution: input.attribution.map(|value| normalize_text(&value)),
            payload_version: if input.candidate.source_attribution_proof.is_some() {2}else{1},
        })
    }
}
