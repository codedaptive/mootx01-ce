// codechi:test rit
//! Public fact-duty integration through current migration admission.

use std::sync::Arc;

use fact_extraction_kit::{
    FactAssertionKind, FactCandidate, FactExtractionError,
    FactExtractionRequest, FactExtractionResponse, FactExtractor, FactExtractorKind,
    FactExtractorModelSpec,
};
use genius_locus_kit::{
    derivations::{DerivationOutcome, DerivationResult, DerivationStore, FactDerivationAdapter},
    EstateCoordinator,
};
use genius_locus_kit_migrations::MigrationChainExt;
use locus_kit::{
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_sqlite::SqliteDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};
use persistence_kit::Storage;
use uuid::Uuid;

const NOW: i64 = 1_790_000_000_000;
const GROUNDED_SOURCE: &str = "Jack's birthday is June 20th.";

#[derive(Clone, Copy)]
enum ResponseKind {
    Grounded,
    Empty,
    Rejected,
}

struct TinyExtractor {
    spec: FactExtractorModelSpec,
    response: ResponseKind,
}

impl FactExtractor for TinyExtractor {
    fn spec(&self) -> &FactExtractorModelSpec { &self.spec }

    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        let candidates = match self.response {
            ResponseKind::Empty => vec![],
            ResponseKind::Grounded => vec![candidate("June 20th", GROUNDED_SOURCE)],
            ResponseKind::Rejected => vec![candidate("July 4th", "Jack's birthday is July 4th.")],
        };
        Ok(FactExtractionResponse {
            source_digest: request.source_digest.clone(),
            provider_id: self.spec.provider_id.clone(),
            model_id: self.spec.model_id.clone(),
            model_version: self.spec.model_version.clone(),
            schema_version: self.spec.schema_version.clone(),
            candidates,
        })
    }
}

fn candidate(object: &str, evidence_quote: &str) -> FactCandidate {
    FactCandidate { source_attribution_proof: None,
        subject: "Jack".into(),
        predicate: "birthday".into(),
        object: object.into(),
        evidence_quote: evidence_quote.into(),
        confidence: 0.97,
        assertion_kind: FactAssertionKind::Asserted,
        search_aliases: vec!["when is Jack's birthday".into()],
    }
}

fn spec() -> FactExtractorModelSpec {
    FactExtractorModelSpec {
        provider_id: "p03-tiny-provider".into(),
        model_id: "p03-tiny".into(),
        model_version: "1".into(),
        schema_version: "kgfact-extraction-v1".into(),
        extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 16_384,
        maximum_facts_per_source: 8,
    }
}

/// One estate database in a directory of its own, removed on drop. The
/// fact-extraction drain lease is a file beside the database
/// (`QueueCheckpointStore::acquire_drain_lease` places it in the database's
/// parent directory), so a database directly in `temp_dir()` would share one
/// lease with any other estate there, including a concurrent run from another
/// checkout. One directory per estate is one lease per estate, as in the product.
struct TempDb(String, std::path::PathBuf);

impl TempDb {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("p03-duty-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("estate.sqlite");
        Self(path.to_string_lossy().into_owned(), dir)
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.1);
    }
}

struct Fixture {
    store: Arc<SqliteDrawerStore>,
    storage: Arc<dyn Storage>,
    coordinator: EstateCoordinator,
    handle: genius_locus_kit::EstateHandle,
    _db: TempDb,
}

fn fixture() -> Fixture {
    let db = TempDb::new();
    let new_database = genius_locus_kit::estate_database_classifier::sqlite_file(std::path::Path::new(&db.0))
        .expect("classify the estate path")
        .expect("a new database");
    let store = Arc::new(SqliteDrawerStore::from_path(&db.0, NOW, None, 5.0).expect("SQLite estate"));
    let storage = store.storage().expect("estate storage");
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(
        Arc::clone(&store) as Arc<dyn DrawerStore>, OwnerCredentials::new("p03-duty-owner"), 0, 100,
    ).expect("open coordinator");
    coordinator.create_current_layout(&handle, new_database, NOW).expect("admit current P03 schema");
    coordinator.permit_fact_extraction_for_testing(&handle, NOW).expect("permit fact extraction");
    Fixture { store, storage, coordinator, handle, _db: db }
}

fn capture(f: &mut Fixture, body: &str) -> String {
    f.coordinator.capture(
        &f.handle,
        CaptureFrame::new(body, CaptureChannel::Typed, "facts", LatticeAnchor::udc("000"), "p03-duty", "test-v1"),
        NOW,
    ).expect("capture source").id
}

fn activate(f: &mut Fixture, response: ResponseKind) {
    f.coordinator.activate_fact_extractor(
        Arc::new(TinyExtractor { spec: spec(), response }), "p03-tiny-recipe", &f.handle,
    ).expect("activate Tiny extractor");
}

fn accepted(f: &Fixture, source_id: &str) -> Option<genius_locus_kit::derivations::DerivationResult> {
    let drawer = f.store.get_drawer(source_id).expect("read source").expect("source exists");
    let estate_id = Uuid::from_bytes(f.handle.estate_uuid).to_string();
    DerivationStore::new(Arc::clone(&f.storage))
        .accepted(&FactDerivationAdapter::work_key(&estate_id, &drawer))
        .expect("read accepted derivation")
}

#[test]
// slow: three migrated SQLite fixtures separately exercise grounded, empty and rejected duty outcomes, including the rejected-source retry and terminal envelope.
fn public_duty_persists_grounded_empty_and_rejected_attempts() {
    let mut grounded = fixture();
    let grounded_id = capture(&mut grounded, GROUNDED_SOURCE);
    activate(&mut grounded, ResponseKind::Grounded);
    let report = grounded.coordinator.run_fact_extraction_batch(&grounded.handle, 16, NOW).expect("grounded duty");
    assert_eq!((report.completed_sources, report.facts_filed, report.failed_sources), (1, 1, 0));
    let grounded_result = accepted(&grounded, &grounded_id).expect("accepted grounded receipt");
    assert_eq!(grounded_result.outcome, DerivationOutcome::CompleteWithResults);
    assert_eq!(grounded_result.artifact_refs.len(), 1);
    let fact = grounded.store.all_kg_facts().expect("published KG facts").into_iter().find(|row| row.source_drawer_id == grounded_id).expect("grounded fact");
    let bindings = grounded.storage.row_store().query("fact_derivation_bindings", None, &[], None, None).expect("fact binding");
    assert_eq!(bindings.len(), 1);
    assert_eq!(bindings[0].get("result_id"), Some(&persistence_kit::types::TypedValue::Text(grounded_result.result_id.clone())));
    assert_eq!(bindings[0].get("id"), Some(&persistence_kit::types::TypedValue::Text(fact.id)));

    let mut empty = fixture();
    let empty_id = capture(&mut empty, "A friendly hello.");
    activate(&mut empty, ResponseKind::Empty);
    let report = empty.coordinator.run_fact_extraction_batch(&empty.handle, 16, NOW).expect("empty duty");
    assert_eq!((report.completed_sources, report.facts_filed, report.failed_sources), (1, 0, 0));
    let empty_result = accepted(&empty, &empty_id).expect("accepted complete-empty receipt");
    assert_eq!(empty_result.outcome, DerivationOutcome::CompleteEmpty);
    assert!(empty_result.artifact_refs.is_empty());
    assert!(empty.store.all_kg_facts().expect("no extracted facts").is_empty());

    let mut rejected = fixture();
    let rejected_id = capture(&mut rejected, GROUNDED_SOURCE);
    activate(&mut rejected, ResponseKind::Rejected);
    let report = rejected.coordinator.run_fact_extraction_batch(&rejected.handle, 16, NOW).expect("rejected duty");
    assert_eq!((report.completed_sources, report.candidates_rejected, report.failed_sources), (0, 1, 1));
    assert!(accepted(&rejected, &rejected_id).is_none(), "ungrounded output never becomes the accepted result");
    assert!(rejected.store.all_kg_facts().expect("rejected facts").is_empty());
    let attempt = rejected.storage.row_store().query("derivation_results", None, &[], None, None)
        .expect("staged rejected attempt").into_iter()
        .find(|row| row.get("source_id") == Some(&persistence_kit::types::TypedValue::Text(rejected_id.clone())))
        .expect("rejected attempt envelope persists without acceptance");
    let envelope = match attempt.get("envelope") {
        Some(persistence_kit::types::TypedValue::Blob(bytes)) => serde_json::from_slice::<DerivationResult>(bytes).expect("decode attempt envelope"),
        other => panic!("expected immutable result envelope blob, got {other:?}"),
    };
    assert_eq!(envelope.outcome, DerivationOutcome::Failed);
    rejected.coordinator.run_fact_extraction_batch(&rejected.handle, 16, NOW + 31_000)
        .expect("retry ungrounded extraction");
    let terminal = rejected.storage.row_store().query("derivation_results", None, &[], None, None)
        .expect("terminal rejected attempt").into_iter().any(|row| match row.get("envelope") {
            Some(persistence_kit::types::TypedValue::Blob(bytes)) =>
                serde_json::from_slice::<DerivationResult>(bytes).expect("decode terminal envelope").outcome == DerivationOutcome::Rejected,
            _ => false,
        });
    assert!(terminal, "exhausted retries persist a rejected outcome");
    assert!(accepted(&rejected, &rejected_id).is_none());
    assert!(rejected.store.all_kg_facts().expect("no rejected facts").is_empty());
}
