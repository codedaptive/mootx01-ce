// support.rs: the folder's one support file, over 150 lines because it holds every fixture and helper the folder's tests share.
use corpus_kit::basis_store::BasisStore;
use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use corpus_kit_providers::{RoomTopicBuildOptions, RoomTopicDocument, RoomTopicStore};
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage,
    StoragePredicate, TypedValue,
};
use serde::Deserialize;
use std::sync::{atomic::AtomicBool, Arc};
use synapsekit::VectorStore;
use uuid::Uuid;

use crate::scratch;
use scratch::ScratchDir;

// ── Constants ──────────────────────────────────────────────────────────────

/// Deterministic epoch-millis shared by every test. Never SystemTime::now().
pub(super) const NOW_MILLIS: i64 = 1_790_000_000_000;

/// The membership revision every build in these tests is stamped with.
pub(super) const MEMBERSHIP: &str = "fixture-membership-v1";

// ── Scratch estate and storage helpers ─────────────────────────────────────

/// A fresh on-disk estate, removed when the returned guard drops.
pub(super) fn scratch_configuration() -> (EstateConfiguration, ScratchDir) {
    let scratch = ScratchDir::new("shadow-reclaim-topic");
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
/// provider tables the room topic owner writes. Called once before the restart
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
    (storage, vectors)
}

/// The `serving_generation` the `vector_generations` registry holds for
/// `model_id`, read from storage. 0 when the registry has no row.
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

// ── Orphans and builds ─────────────────────────────────────────────────────

/// Leave an orphan the way a stopped build does: begin a shadow generation for
/// `model_id` on the estate's VectorStore. Returns the orphan's generation G.
pub(super) fn seed_orphan(vectors: &VectorStore, model_id: &str) -> i64 {
    *vectors
        .begin_shadow_generation(&[model_id])
        .expect("begin orphan shadow")
        .get(model_id)
        .expect("orphan generation allocated")
}

/// One completed build over the fixture cohort: the room's first published generation.
pub(super) fn publish_first_generation(store: &RoomTopicStore, fixture: &Fixture) {
    let report = store
        .build(
            &fixture.room_id,
            MEMBERSHIP,
            &fixture.documents(),
            &fixture.options(),
            NOW_MILLIS,
            || Ok(true),
            &AtomicBool::new(false),
        )
        .expect("setup: first room build");
    assert!(report.completed, "setup: the first room build completes: {report:?}");
}

// ── P07 fixture ────────────────────────────────────────────────────────────

/// The subset of the P07 room-topic fixture these tests read.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Fixture {
    #[serde(rename = "roomID")]
    pub(super) room_id: String,
    rank: usize,
    max_iterations: usize,
    minimum_sources: usize,
    seed: u64,
    sources: Vec<Source>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Source {
    id: String,
    #[serde(rename = "chestID")]
    chest_id: String,
    text: String,
    raw_state: i64,
    raw_sensitivity: i64,
}

impl Source {
    fn document(&self) -> RoomTopicDocument {
        RoomTopicDocument {
            id: self.id.clone(),
            chest_id: self.chest_id.clone(),
            revision: 1,
            digest: format!("fixture-v1/{}/{}", self.id, self.text),
            text: self.text.clone(),
            raw_state: self.raw_state,
            raw_sensitivity: self.raw_sensitivity,
        }
    }
}

impl Fixture {
    pub(super) fn documents(&self) -> Vec<RoomTopicDocument> {
        self.sources.iter().map(Source::document).collect()
    }

    pub(super) fn options(&self) -> RoomTopicBuildOptions {
        RoomTopicBuildOptions {
            rank: self.rank,
            max_iterations: self.max_iterations,
            seed: self.seed,
            minimum_sources: self.minimum_sources,
            ..Default::default()
        }
    }
}

pub(super) fn fixture() -> Fixture {
    serde_json::from_str(include_str!(
        "../../../../../GeniusLocusKit/Tests/Fixtures/adr032033/P07-room-topics.json"
    ))
    .expect("P07 room-topic fixture parses")
}
