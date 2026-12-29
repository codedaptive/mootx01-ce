//! Shared setup for the fact-extraction duty suites: the fake extractor, its
//! model spec, the in-memory estate opener, the capture helper and the
//! per-test SQLite estate directory.

use std::sync::Arc;

use fact_extraction_kit::contract::{
    FactAssertionKind, FactCandidate, FactExtractionError, FactExtractionRequest,
    FactExtractionResponse, FactExtractor, FactExtractorKind, FactExtractorModelSpec,
};
use genius_locus_kit::{EstateCoordinator, derivations::DerivationStore};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

pub(super) const NOW: i64 = 1_700_000_000_000;
pub(super) const SOURCE: &str = "Jack's birthday is June 20th.";

/// A directory of its own for one SQLite estate, removed on drop. The
/// fact-extraction drain lease is a file beside the database
/// (`QueueCheckpointStore::acquire_drain_lease` places it in the database's
/// parent directory), so two tests whose databases share `temp_dir()` contend
/// for one lease when the harness runs them in parallel and the loser's batch
/// returns an empty report. One directory per test is one lease per estate, as
/// in the product, where every estate lives in its own directory.
pub(super) struct EstateDir(std::path::PathBuf);
impl EstateDir {
    pub(super) fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("{prefix}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    pub(super) fn database(&self) -> std::path::PathBuf { self.0.join("estate.sqlite") }
}
impl Drop for EstateDir {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

pub(super) struct FakeExtractor {
    pub(super) spec: FactExtractorModelSpec,
    pub(super) empty: bool,
    pub(super) grounded: bool,
}

impl FactExtractor for FakeExtractor {
    fn spec(&self) -> &FactExtractorModelSpec {
        &self.spec
    }

    fn extract(
        &self,
        request: &FactExtractionRequest,
    ) -> Result<FactExtractionResponse, FactExtractionError> {
        Ok(FactExtractionResponse {
            source_digest: request.source_digest.clone(),
            provider_id: self.spec.provider_id.clone(),
            model_id: self.spec.model_id.clone(),
            model_version: self.spec.model_version.clone(),
            schema_version: self.spec.schema_version.clone(),
            candidates: if self.empty || (self.grounded && !request.source_text.contains(SOURCE)) {
                vec![]
            } else {
                vec![FactCandidate { source_attribution_proof: None,
                    subject: "Jack".into(),
                    predicate: "birthday".into(),
                    object: if self.grounded {
                        "June 20th"
                    } else {
                        "July 4th"
                    }
                    .into(),
                    evidence_quote: if self.grounded {
                        SOURCE
                    } else {
                        "Jack's birthday is July 4th."
                    }
                    .into(),
                    confidence: 0.97,
                    assertion_kind: FactAssertionKind::Asserted,
                    search_aliases: vec!["when is Jack's birthday".into()],
                }]
            },
        })
    }
}

pub(super) fn spec() -> FactExtractorModelSpec {
    FactExtractorModelSpec {
        provider_id: "test-provider".into(),
        model_id: "nuextract-test".into(),
        model_version: "q8".into(),
        schema_version: "kgfact-extraction-v1".into(),
        extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 16_384,
        maximum_facts_per_source: 8,
    }
}

pub(super) fn open() -> (
    EstateCoordinator,
    genius_locus_kit::EstateHandle,
    Arc<InMemoryDrawerStore>,
) {
    let mut coordinator = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let handle = coordinator
        .open(
            Arc::clone(&store) as Arc<dyn DrawerStore>,
            OwnerCredentials::new("fact-duty"),
            0,
            100,
        )
        .expect("open");
    let storage = DrawerStore::storage(store.as_ref()).expect("fresh storage");
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
    coordinator.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
    (coordinator, handle, store)
}

pub(super) fn capture(
    coordinator: &EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    body: &str,
) -> String {
    coordinator
        .capture(
            handle,
            CaptureFrame::new(
                body,
                CaptureChannel::Typed,
                "facts",
                LatticeAnchor::udc("000"),
                "test",
                "test-v1",
            ),
            NOW,
        )
        .expect("capture")
        .id
}
