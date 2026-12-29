//! `StubExtractor`: a deterministic `FactExtractor` with no subprocess, used by
//! the seam tests of signal 14.

use fact_extraction_kit::contract::{
    FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor,
    FactExtractorKind, FactExtractorModelSpec,
};
use genius_locus_kit::EstateCoordinator;

// ---------------------------------------------------------------------------
// Stub extractor (deterministic, no subprocess)
// ---------------------------------------------------------------------------

/// Minimal `FactExtractor` that always returns an empty response. The spec
/// fields produce a deterministic recipe ID:
/// "stub-provider:stub-model:stub-v1".
pub(super) struct StubExtractor {
    spec: FactExtractorModelSpec,
    pub(super) coordinator_probe: Option<std::sync::Weak<std::sync::Mutex<EstateCoordinator>>>,
}

impl StubExtractor {
    pub(super) fn new() -> Self {
        Self {
            coordinator_probe: None,
            spec: FactExtractorModelSpec {
                provider_id: "stub-provider".into(),
                model_id: "stub-model".into(),
                model_version: "stub-v1".into(),
                schema_version: "kgfact-extraction-v1".into(),
                extractor_kind: FactExtractorKind::SpecializedModel,
                maximum_input_characters: 4096,
                maximum_facts_per_source: 8,
            },
        }
    }
}

impl FactExtractor for StubExtractor {
    fn spec(&self) -> &FactExtractorModelSpec {
        &self.spec
    }

    fn extract(
        &self,
        request: &FactExtractionRequest,
    ) -> Result<FactExtractionResponse, FactExtractionError> {
        if let Some(probe) = &self.coordinator_probe {
            let coordinator = probe.upgrade().expect("coordinator alive");
            assert!(coordinator.try_lock().is_ok(), "inference must not hold the resident coordinator mutex");
        }
        Ok(FactExtractionResponse {
            source_digest: request.source_digest.clone(),
            provider_id: self.spec.provider_id.clone(),
            model_id: self.spec.model_id.clone(),
            model_version: self.spec.model_version.clone(),
            schema_version: self.spec.schema_version.clone(),
            candidates: vec![],
        })
    }
}
