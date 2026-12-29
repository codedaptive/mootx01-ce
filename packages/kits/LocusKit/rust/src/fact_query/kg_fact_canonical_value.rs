use super::*;

/// Typed canonical data kept beside a legacy KGFact. Its JSON form matches the
/// Swift `KGFactCanonicalValue` Codable form exactly, so both ports read and
/// write the same stored `kg_fact_canonical_values.canonical_payload`: camelCase
/// keys (`catalogID`, `shapeID`, `predicateID`), the assertion kind as its Int
/// raw value, absent optionals omitted. `FactCanonicalValueStore::encoded_payload`
/// writes the bytes (keys sorted, Swift double text); the shared vector
/// `Tests/Conformance/canonical_payload_v1.json` pins them. The string fields
/// decode only Swift's enum raw values, so both ports accept the same payloads.
// `PartialEq` without `Eq`: the template payload carries `f64` confidences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct KGFactCanonicalValue {
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub template_payload: Option<KGFactTemplatePayload>,
    /// Decoding checks its shape.
    #[serde(default,skip_serializing_if="Option::is_none",deserialize_with="swift_proof")]
    pub source_attribution_proof: Option<serde_json::Value>,
    #[serde(rename="catalogID")]
    pub catalog_id: String,
    pub catalog_digest: String,
    #[serde(rename="shapeID")]
    pub shape_id: String,
    #[serde(rename="predicateID")]
    pub predicate_id: String,
    /// Swift `KGFactCanonicalValueType`: `text` or `date`.
    #[serde(deserialize_with="swift_value_type")]
    pub value_type: String,
    pub normalized_value: String,
    /// Swift `KGFactTemporalPrecision`: `day`, `minute`, `second`, `monthDay`, `month` or `year`.
    #[serde(default,skip_serializing_if="Option::is_none",deserialize_with="swift_temporal_precision")]
    pub temporal_precision: Option<String>,
    pub assertion_kind: crate::kg_fact_operational::KGAssertionKind,
    /// Swift `KGFactPolarity`: `positive`, `negative` or `unknown`.
    #[serde(deserialize_with="swift_polarity")]
    pub polarity: String,
    /// Swift `KGFactModality`: `factual`, `quoted`, `hypothetical` or `uncertain`.
    #[serde(deserialize_with="swift_modality")]
    pub modality: String,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub attribution: Option<String>,
    /// Integer decoded as the shared payload format requires (`swift_int`).
    #[serde(deserialize_with="swift_int")]
    pub payload_version: i64,
}
