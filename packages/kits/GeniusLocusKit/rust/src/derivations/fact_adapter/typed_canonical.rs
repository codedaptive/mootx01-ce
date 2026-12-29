//! `FactDerivationAdapter` typed identity and canonical values: the typed work key, the
//! canonical storage guard, and the stored LocusKit form of a canonical value.

use locus_kit::drawer::Drawer;
use locus_kit::kg_fact::KGFact;

use crate::derivations::{DerivationIdentity, WorkKey};
use super::FactDerivationAdapter;

impl FactDerivationAdapter {
    pub const TYPED_SEMANTIC_RECIPE_ID: &'static str = "canonical-shaped-grounded-v1";
    /// The typed fact work key's target policy revision. The value is part of
    /// the wire contract: a receiver accepts typed fact results from any device
    /// that filed them under this exact revision. `mootx01 upgrade` re-derives
    /// results filed under an earlier revision
    /// (`genius_locus_kit_migrations::rederive_retired_typed_fact_results`).
    pub fn typed_target_policy_revision() -> String { format!("fact-catalog-v1:{}:partial-facts-v1", fact_extraction_kit::FactShapeCatalog::DIGEST) }
    pub fn typed_work_key(estate_id: &str, source: &Drawer) -> WorkKey {
        WorkKey::new(Self::source_revision(estate_id, source), Self::TASK_ID,
            Self::TYPED_SEMANTIC_RECIPE_ID, fact_extraction_kit::FactShapeCatalog::CATALOG_ID,
            Self::typed_target_policy_revision())
    }
    /// The storage guard for one typed candidate. A template value is checked
    /// against `library`, the active extractor's template library (the
    /// projection lives in the library, CONTRACT C15); without one it is
    /// refused.
    pub(super) fn validates_canonical(candidate:&fact_extraction_kit::FactCandidate,value:&fact_extraction_kit::CanonicalFactValue,source:&str,
        library:Option<&fact_extraction_kit::FactTemplateLibrary>)->bool {
        if value.template_payload.is_some() {
            return library.is_some_and(|library| fact_extraction_kit::validate_template_candidate(candidate,value,source,library));
        }
        fact_extraction_kit::CanonicalFactNormalizer::normalize(fact_extraction_kit::CanonicalFactInput {
            candidate,polarity:value.polarity,modality:value.modality,attribution:value.attribution.clone() }).as_ref().ok()==Some(value)
    }
    /// The KGFact template mask for a typed candidate's canonical value
    /// (ADR-037): the template payload's library bit as a single-bit mask, or
    /// 0 when the value has no template payload, the payload predates template
    /// bits, or the bit is outside 0–62.
    pub(crate) fn template_bitmap(value: &fact_extraction_kit::CanonicalFactValue) -> i64 {
        value.template_payload.as_ref().and_then(|payload| payload.bit)
            .and_then(|bit| KGFact::template_bitmap_for_bits(&[bit])).unwrap_or(0)
    }
    /// The stored LocusKit form of a typed candidate's canonical value, built
    /// field by field: the assertion kind is the published fact's, the vocabulary
    /// fields carry the same raw values, and the template payload and the
    /// source attribution proof keep their JSON form. The receiver compares a
    /// stored row with this conversion of the artifact's value.
    pub(crate) fn stored_canonical_value(value: &fact_extraction_kit::CanonicalFactValue,
        assertion_kind: locus_kit::kg_fact_operational::KGAssertionKind)
        -> Result<locus_kit::fact_query::KGFactCanonicalValue, String> {
        use fact_extraction_kit::{CanonicalFactModality, CanonicalFactPolarity, CanonicalFactValueType, CanonicalTemporalPrecision};
        let value_type = match value.value_type { CanonicalFactValueType::Text => "text", CanonicalFactValueType::Date => "date" };
        let temporal_precision = value.temporal_precision.map(|precision| match precision {
            CanonicalTemporalPrecision::Day => "day", CanonicalTemporalPrecision::Minute => "minute",
            CanonicalTemporalPrecision::Second => "second", CanonicalTemporalPrecision::MonthDay => "monthDay",
            CanonicalTemporalPrecision::Month => "month", CanonicalTemporalPrecision::Year => "year",
        }.to_owned());
        let polarity = match value.polarity {
            CanonicalFactPolarity::Positive => "positive", CanonicalFactPolarity::Negative => "negative",
            CanonicalFactPolarity::Unknown => "unknown",
        };
        let modality = match value.modality {
            CanonicalFactModality::Factual => "factual", CanonicalFactModality::Quoted => "quoted",
            CanonicalFactModality::Hypothetical => "hypothetical", CanonicalFactModality::Uncertain => "uncertain",
        };
        // Both template payload types and both proof types share one camelCase JSON form.
        let template_payload = value.template_payload.as_ref()
            .map(|payload| serde_json::to_value(payload).and_then(serde_json::from_value)).transpose().map_err(|e| e.to_string())?;
        let source_attribution_proof = value.source_attribution_proof.as_ref()
            .map(serde_json::to_value).transpose().map_err(|e| e.to_string())?;
        Ok(locus_kit::fact_query::KGFactCanonicalValue {
            template_payload, source_attribution_proof,
            catalog_id: value.catalog_id.clone(), catalog_digest: value.catalog_digest.clone(),
            shape_id: value.shape_id.clone(), predicate_id: value.predicate_id.clone(),
            value_type: value_type.into(), normalized_value: value.normalized_value.clone(), temporal_precision,
            assertion_kind, polarity: polarity.into(), modality: modality.into(),
            attribution: value.attribution.clone(), payload_version: value.payload_version.into(),
        })
    }
    pub(crate) fn canonical_identity(value: &fact_extraction_kit::CanonicalFactValue) -> Result<String, String> {
        Ok(DerivationIdentity::raw_digest(&DerivationIdentity::canonical_data(value).map_err(|e|e.to_string())?))
    }
}
