//! Shared estates, recall requests and the frozen-estate fixture for the
//! dreaming-queue parity tests.
//! Past 150 lines: this folder's one setup file: the shared estates, the recall requests and the
//! frozen-estate fixture with its encoder.

use std::sync::Arc;
use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::attached_corpus::attached_corpus;
use crate::scratch::ScratchDir;
use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling, SpanEncoder};
use corpus_kit::{
    CorpusContentConfiguration, CorpusContentEngine, CorpusIndexUnitPolicy, CorpusOperatingMode,
    EmbeddingModelConfig,
};
use genius_locus_kit::intake::LocusDrawerContentSource;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::BackendConfiguration;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring,
    RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

/// Deterministic wall-clock reference (epoch-ms). Used for all capture/recall calls
/// so tests are deterministic (GENIUSLOCUSKIT_SPEC I-8: never call SystemTime::now() inside engines).
pub(super) const NOW_MS: i64 = 1_720_000_000_000;

/// A recall frame that matches every live drawer in the estate (Filter::Unconfirmed).
pub(super) fn recall_all() -> RecallFrame {
    RecallFrame::new(vec![Filter::Unconfirmed])
}

/// Build a CaptureFrame with distinct content for each drawer.
fn cap_frame(idx: usize) -> CaptureFrame {
    CaptureFrame::new(
        format!("dreaming-test-drawer-{idx}"),
        CaptureChannel::Typed,
        "dreaming-test-room",
        LatticeAnchor::udc("0"),
        "dreaming-queue-tests",
        "test-embed-v1",
    )
}

/// Open a fresh InMemory estate and return (coordinator, handle).
pub(super) fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW_MS, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("dreaming-test-owner"), 0, 100)
        .expect("open estate");
    (coord, handle)
}

/// Capture `count` distinct drawers and return their ids.
pub(super) fn capture_drawers(
    coord: &mut EstateCoordinator,
    handle: &EstateHandle,
    count: usize,
) -> Vec<String> {
    (0..count)
        .map(|i| {
            coord
                .capture(handle, cap_frame(i), NOW_MS + i as i64)
                .expect("capture")
                .id
        })
        .collect()
}

/// Build an external-origin GLKRecallRequest for the LocusOnly lane.
/// This is the production MCP path: recall_scored with origin=External.
pub(super) fn external_recall_request() -> GLKRecallRequest {
    GLKRecallRequest::new(
        recall_all(),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::External,
    )
}

/// Build an internal-origin GLKRecallRequest. Must NEVER enqueue dreaming items.
pub(super) fn internal_recall_request() -> GLKRecallRequest {
    GLKRecallRequest::new(
        recall_all(),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
    // origin defaults to Internal — B-10a
}

pub(super) struct FrozenFixture {
    scratch: ScratchDir,
    pub(super) coord: EstateCoordinator,
    pub(super) handle: EstateHandle,
    store: Arc<SqliteDrawerStore>,
    sibling: PathBuf,
}

impl FrozenFixture {
    pub(super) fn new(tag: &str) -> Self {
        Self::build(tag, |_, _, _| {})
    }

    /// A frozen estate whose drawers an attached corpus indexed while it was
    /// writable. The writable phase reads the corpus once and flushes its
    /// vector store, so the sidecar it leaves matches the stored vectors and a
    /// frozen read loads it without rebuilding.
    pub(super) fn with_indexed_corpus(tag: &str) -> Self {
        Self::build(tag, |coord, handle, ids| {
            let corpus = attached_corpus(coord, handle, frozen_corpus_models());
            for id in ids {
                assert!(corpus.index_content(id, NOW_MS).expect("index"), "captured drawer {id} must index");
            }
            corpus.recall("dreaming test drawer", 10).expect("writable recall");
            corpus.shared_vector_store().flush().expect("flush sidecar");
        })
    }

    /// `writable` runs on the writable estate after the capture, before close.
    fn build(tag: &str, writable: impl FnOnce(&EstateCoordinator, &EstateHandle, &[String])) -> Self {
        let scratch = ScratchDir::new(tag);
        let path = scratch.file("estate.sqlite");
        let store = Arc::new(SqliteDrawerStore::from_path(&path, NOW_MS, None, 5.0).unwrap());
        let config = store.storage().unwrap().configuration().queue_sibling("queue.sqlite").unwrap();
        let sibling = match config.backend {
            BackendConfiguration::Sqlite { path, .. } => PathBuf::from(path),
            _ => panic!("SQLite estate must have a SQLite sibling"),
        };
        let mut coord = EstateCoordinator::new();
        let handle = coord.open(store.clone(), OwnerCredentials::new("frozen-owner"), 0, 100).unwrap();
        let ids = capture_drawers(&mut coord, &handle, 3);
        writable(&coord, &handle, &ids);
        coord.close(&handle).unwrap();
        drop(coord);
        drop(store);
        for suffix in ["", "-wal", "-shm"] {
            let file = PathBuf::from(format!("{}{suffix}", sibling.display()));
            if file.exists() { std::fs::remove_file(file).unwrap(); }
        }
        let store = Arc::new(SqliteDrawerStore::from_path(&path, NOW_MS, None, 5.0).unwrap());
        let mut coord = EstateCoordinator::new();
        let handle = coord.open_with_policy(store.clone(), OwnerCredentials::new("frozen-owner"),
            0, 100, false, true).unwrap();
        Self { scratch, coord, handle, store, sibling }
    }

    pub(super) fn snapshot(&self) -> FrozenSnapshot {
        let traces = self.store.count_recall_traces().unwrap();
        let names = std::fs::read_dir(self.scratch.path()).unwrap()
            .map(|entry| entry.unwrap().file_name()).collect();
        let main = std::fs::read(self.scratch.file("estate.sqlite")).unwrap();
        let wal = std::fs::read(self.scratch.file("estate.sqlite-wal")).ok();
        let sidecar = std::fs::read(self.scratch.file("estate.vectors.vec")).ok();
        FrozenSnapshot { names, main, wal, sidecar, traces }
    }

    pub(super) fn assert_unchanged(&self, before: FrozenSnapshot) {
        let after = self.snapshot();
        assert_eq!(after.names, before.names, "frozen operation must not create files");
        assert!(!self.sibling.exists(), "frozen operation must not create the queue sibling");
        assert_eq!(after.main, before.main, "frozen operation must not change estate bytes");
        assert_eq!(after.wal, before.wal, "frozen operation must not change WAL bytes");
        assert_eq!(after.sidecar, before.sidecar, "frozen operation must not change vector sidecar bytes");
        assert_eq!(after.traces, before.traces, "frozen operation must not write recall traces");
    }
}

pub(super) struct FrozenSnapshot {
    names: BTreeSet<std::ffi::OsString>,
    main: Vec<u8>,
    wal: Option<Vec<u8>>,
    pub(super) sidecar: Option<Vec<u8>>,
    traces: usize,
}

fn frozen_corpus_models() -> Vec<EmbeddingModelConfig> {
    vec![EmbeddingModelConfig::Deterministic]
}

/// The frozen estate's attached corpus, opened read-only: no migration and no
/// write, so the frozen snapshot can stay byte-identical.
pub(super) fn readonly_attached_corpus(coord: &EstateCoordinator, handle: &EstateHandle) -> Arc<CorpusContentEngine> {
    let config = CorpusContentConfiguration::new(CorpusOperatingMode::Attached, CorpusIndexUnitPolicy::WholeContent)
        .expect("attached whole-content configuration");
    let source = Arc::new(LocusDrawerContentSource::new(coord.estate_for(handle).expect("open estate").clone()));
    let storage = coord.inventory_snapshot_storage(handle).expect("estate storage");
    Arc::new(CorpusContentEngine::open_readonly(storage, config, source, frozen_corpus_models())
        .expect("open read-only attached corpus"))
}

pub(super) struct FrozenEncoder { spec: EncoderModelSpec }
impl FrozenEncoder {
    pub(super) fn new() -> Self {
        Self { spec: EncoderModelSpec { model_id: "frozen-arctic".into(), model_version: "1".into(),
            dim: 2, query_prefix: String::new(), doc_prefix: String::new(), pooling: Pooling::Mean,
            tokenizer_hash: "frozen".into(), window_words: 60, overlap_divisor: 2,
            max_spans: 8, max_sequence: 512 } }
    }
}
impl SpanEncoder for FrozenEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.spec }
    fn encode_query(&self, _: &str) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0, 0.0]) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|_| vec![1.0, 0.0]).collect())
    }
}
