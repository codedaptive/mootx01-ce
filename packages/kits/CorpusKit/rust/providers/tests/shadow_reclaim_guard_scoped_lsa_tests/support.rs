use corpus_kit::basis_store::BasisStore;
use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use corpus_kit::provider_coverage_store::CorpusProviderCoverageStore;
use corpus_kit_providers::{ScopedBuildRequest, ScopedLsaDocument, ScopedLsaIndex};
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage, StoragePredicate,
    TypedValue,
};
use std::collections::BTreeSet;
use std::sync::Arc;
use synapsekit::VectorStore;
use uuid::Uuid;

use crate::scratch;
use scratch::ScratchDir;

// ── Constants ──────────────────────────────────────────────────────────────

/// Deterministic epoch-millis shared by every test. Never SystemTime::now().
pub(super) const NOW_MILLIS: i64 = 1_790_000_000_000;

/// The wing whose LSA model is `lsa-v1/<wing>`. It must be a UUID: the scoped
/// model parser rejects any other shape.
pub(super) const WING: &str = "5a1e0c3e-7f4b-4c1a-9d2e-0b6f1a2c3d41";

/// The estate-wide LSA model that `reclaim_estate_lsa` owns.
pub(super) const LEGACY_MODEL_ID: &str = "lsa-v1";

/// The model_version every LSA basis, count and reference row is written under.
pub(super) const MODEL_VERSION: &str = "1.1.0";

/// A content ID that is not in the cohort. Only the stale row written for T4 uses it.
pub(super) const GHOST_CONTENT: &str = "ghost-doc";

// ── Scratch estate and storage helpers ─────────────────────────────────────

/// A fresh on-disk estate, removed when the returned guard drops.
pub(super) fn scratch_configuration() -> (EstateConfiguration, ScratchDir) {
    let scratch = ScratchDir::new("shadow-reclaim-lsa");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: scratch.file("estate.sqlite"),
            busy_timeout_secs: 5.0,
        },
    );
    (config, scratch)
}

/// Open the estate over a new SqliteStorage and VectorStore, migrating the
/// provider tables the scoped LSA owner writes. Called once before the restart
/// and once after it.
pub(super) fn open(config: &EstateConfiguration) -> (Arc<dyn Storage>, Arc<VectorStore>) {
    let storage: Arc<dyn Storage> =
        Arc::new(SqliteStorage::new(config.clone()).expect("open SQLite storage"));
    let vectors = Arc::new(VectorStore::open(storage.clone()).expect("open VectorStore"));
    storage
        .migrate(&BasisStore::schema_declaration())
        .expect("migrate basis tables");
    storage
        .migrate(&CorpusProviderCountsStore::schema_declaration())
        .expect("migrate count tables");
    storage
        .migrate(&CorpusProviderCoverageStore::schema_declaration())
        .expect("migrate coverage tables");
    (storage, vectors)
}

/// The `serving_generation` the `vector_generations` registry holds for
/// `model_id`, read from storage. 0 when the registry has no row, the default
/// ScopedLsaIndex uses.
pub(super) fn serving_generation(storage: &dyn Storage, model_id: &str) -> i64 {
    let rows = storage
        .row_store()
        .query(
            "vector_generations",
            Some(&StoragePredicate::Eq(
                Column::new("vector_generations", "model_id"),
                TypedValue::Text(model_id.to_string()),
            )),
            &[],
            Some(1),
            None,
        )
        .expect("query vector_generations");
    match rows.first().and_then(|row| row.get("serving_generation")) {
        Some(TypedValue::Int(value)) => *value,
        _ => 0,
    }
}

/// The content IDs of the reference rows stored under `key` (`<model>@G`).
pub(super) fn reference_content_ids(storage: &Arc<dyn Storage>, key: &str) -> BTreeSet<String> {
    CorpusProviderCountsStore::new(storage.clone())
        .references(key, MODEL_VERSION)
        .expect("read reference rows")
        .into_iter()
        .map(|row| row.content_id)
        .collect()
}

// ── Orphans and cohorts ────────────────────────────────────────────────────

/// Leave an orphan the way a stopped build does: begin a shadow generation for
/// `model_id` on the estate's VectorStore. Returns the orphan's generation G.
pub(super) fn seed_orphan(vectors: &VectorStore, model_id: &str) -> i64 {
    *vectors
        .begin_shadow_generation(&[model_id])
        .expect("begin orphan shadow")
        .get(model_id)
        .expect("orphan generation allocated")
}

/// Four documents with overlapping vocabulary, so the LSA basis has a rank.
pub(super) fn cohort() -> Vec<ScopedLsaDocument> {
    [
        ("lsa-doc-a", "reliability queue latency retries backoff"),
        ("lsa-doc-b", "orchard apple pruning harvest ladder"),
        ("lsa-doc-c", "reliability uptime incident postmortem latency"),
        ("lsa-doc-d", "orchard blossom frost irrigation harvest"),
    ]
    .into_iter()
    .map(|(id, text)| ScopedLsaDocument {
        id: id.to_string(),
        revision: 1,
        digest: format!("digest-{id}"),
        text: text.to_string(),
    })
    .collect()
}

/// A build request for the wing, admitting at most `max_documents` documents.
pub(super) fn request(max_documents: usize) -> ScopedBuildRequest {
    ScopedBuildRequest {
        wing_id: WING.to_string(),
        membership_revision: "membership-v1".to_string(),
        max_documents,
        now_millis: NOW_MILLIS,
    }
}

/// One completed wing build over the cohort: the model's first published generation.
pub(super) fn publish_first_generation(storage: &Arc<dyn Storage>, vectors: &Arc<VectorStore>) {
    let index = ScopedLsaIndex::new(storage.clone(), vectors.clone());
    let documents = cohort();
    let report = index
        .build_wing_lsa(&request(documents.len()), &documents, || Ok(true))
        .expect("setup: first wing build");
    assert!(report.completed, "setup: the first wing build completes: {report:?}");
}
