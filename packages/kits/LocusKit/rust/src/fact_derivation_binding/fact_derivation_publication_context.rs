// `PartialEq` without `Eq`: canonical values carry `f64` confidences.
#[derive(Clone, Debug, PartialEq)]
pub struct FactDerivationPublicationContext {
    pub result_id: String,
    pub work_key_digest: String,
    pub source_revision_digest: String,
    pub expected_content_kind: i64,
    pub source_complete: bool,
    /// The canonical value of each typed fact, keyed by fact id (the stored
    /// form, `FactCanonicalValueStore`). Publication writes it for a new fact
    /// and for a refreshed one, and leaves a withdrawn row's value alone
    /// (LOCUSKIT_SPEC § FACT_EXTRACTION, Identity refresh). Empty for an
    /// untyped result.
    pub canonical_values: std::collections::BTreeMap<String, crate::fact_query::KGFactCanonicalValue>,
}
