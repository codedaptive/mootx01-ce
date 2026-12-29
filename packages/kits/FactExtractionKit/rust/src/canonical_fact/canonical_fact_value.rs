use serde::{Deserialize, Serialize};

use super::{CanonicalFactModality, CanonicalFactPolarity, CanonicalFactValueType, CanonicalTemporalPrecision};
use crate::FactAssertionKind;

/// GeniusLocusKit's derivation receiver decodes this type from another
/// device's bytes: a field added here or to a nested type is classified in its
/// received JSON positions (dictionary, identifier, integer, text or number:
/// Rust `received_json`, Swift `ReceivedJSON`).
// `PartialEq` without `Eq`: the template payload carries `f64` confidences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CanonicalFactValue {
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub template_payload: Option<crate::FactTemplatePayload>,
    #[serde(default,rename="sourceAttributionProof",skip_serializing_if="Option::is_none")]
    pub source_attribution_proof: Option<crate::SourceAttributionProof>,
    pub catalog_id: String,
    pub catalog_digest: String,
    pub shape_id: String,
    pub predicate_id: String,
    pub value_type: CanonicalFactValueType,
    pub normalized_value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temporal_precision: Option<CanonicalTemporalPrecision>,
    pub assertion_kind: FactAssertionKind,
    pub polarity: CanonicalFactPolarity,
    pub modality: CanonicalFactModality,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribution: Option<String>,
    pub payload_version: u32,
}
