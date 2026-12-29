//! The output of the deterministic linguistic pipeline. Pure data, so callers
//! can serialize it and conformance-test it cross-language.
//!
//! Consumed by GeniusLocusKit's capture verb path and by the
//! standing-signal enrichment scheduler. The enrichment
//! status bits are OR'd into the provenance column's bits 36-41
//! per cookbook section 2.5.

mod lattice_anchor_inference;
mod linguistic_pipeline_mode;
mod anchor_confidence;
mod anchor_confidence_impl;
mod enrichment_status;
mod enrichment_status_impl;

pub use lattice_anchor_inference::LatticeAnchorInference;
pub use linguistic_pipeline_mode::LinguisticPipelineMode;
pub use anchor_confidence::AnchorConfidence;
pub use enrichment_status::EnrichmentStatus;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inference_roundtrips_through_json() {
        let inference = LatticeAnchorInference {
            code: "004.42".to_string(),
            wikidata_qid: Some("Q21198".to_string()),
            confidence: AnchorConfidence::Medium.raw(),
            enrichment_status_bits: EnrichmentStatus::QidCompleted.raw(),
            pipeline_mode: LinguisticPipelineMode::DeterministicReference,
        };
        let json = serde_json::to_string(&inference).expect("serialize");
        let decoded: LatticeAnchorInference = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(decoded, inference);
    }

    #[test]
    fn confidence_levels_match_provenance_field_values() {
        assert_eq!(AnchorConfidence::Null.raw(), 0);
        assert_eq!(AnchorConfidence::Low.raw(), 16);
        assert_eq!(AnchorConfidence::Medium.raw(), 32);
        assert_eq!(AnchorConfidence::High.raw(), 48);
        assert_eq!(AnchorConfidence::Verified.raw(), 56);
    }

    #[test]
    fn enrichment_status_values_match_cookbook_section_2_5() {
        assert_eq!(EnrichmentStatus::None.raw(), 0);
        assert_eq!(EnrichmentStatus::QidPending.raw(), 1);
        assert_eq!(EnrichmentStatus::QidCompleted.raw(), 2);
        assert_eq!(EnrichmentStatus::ClosureCached.raw(), 3);
        assert_eq!(EnrichmentStatus::QidProposed.raw(), 4);
    }

    #[test]
    fn pipeline_mode_serializes_kebab_case() {
        let m = LinguisticPipelineMode::DeterministicReference;
        let s = serde_json::to_string(&m).expect("serialize");
        assert_eq!(s, "\"deterministic-reference\"");

        let m2 = LinguisticPipelineMode::AppleNlAccel;
        let s2 = serde_json::to_string(&m2).expect("serialize");
        assert_eq!(s2, "\"apple-nl-accel\"");
    }
}
