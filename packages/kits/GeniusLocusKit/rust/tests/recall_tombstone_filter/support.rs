// Shared setup for the recall_tombstone_filter pieces: the provisioned estate, the
// CorpusKit tombstone, recall requests, the signal fixtures and the failure-rule pairs.
// Past 150 lines: this folder's one setup file: the estate, the tombstone, the requests, the signal
// fixtures and the failure pairs.

use std::sync::Arc;
use corpus_kit::corpus::EmbeddingModelConfig;
use corpus_kit::index_state_store::{CorpusIndexState, CorpusIndexStateStore};
use engram_lib::Engram;
use genius_locus_kit::coordinator::{EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use genius_locus_kit::{SchedulerSignalContext, SchedulerSignalEmission, SchedulerSignalID};
use genius_locus_kit::WriteMode;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::{CaptureFrame, TunnelCaptureFrame};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

use super::failing_tombstones::{TombstoneFault, provision_glk_estate_with_failing_tombstones};

/// The suite's one instant, epoch milliseconds: the Swift twin's
/// `Date(timeIntervalSince1970: 1_750_000_000)` (RecallTombstoneFilterTests).
pub(super) const NOW: i64 = 1_750_000_000_000;
/// One day in milliseconds.
pub(super) const DAY: i64 = 86_400_000;

/// A provisioned `Glk` estate (LocusKit + Corpus + the shared VectorStore) and
/// the storage CorpusKit's index state lives on.
pub(super) fn provision_glk_estate() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let storage_dyn: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let params = EstateProvisionParams {
        estate_name: "Recall Tombstone Filter Estate".to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };
    let handle = coord
        .provision(
            new_database,
            store,
            Arc::clone(&storage_dyn),
            None,
            OwnerCredentials::new("owner-tombstone-filter"),
            params,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision GLK estate");
    (coord, handle, storage_dyn)
}

pub(super) fn frame(content: &str, room: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("000"),
        "tombstone-filter-tests",
        "test-model-v1",
    )
}

/// Tombstone `id` as CorpusKit's remove path does when a claimed family keeps
/// the vector rows: the index-state row becomes removed with bit 16, and no
/// vector row is deleted. A drawer CorpusKit never indexed gets its row first,
/// because `soft_remove` leaves an absent row absent.
pub(super) fn tombstone(id: &str, storage: &Arc<dyn Storage>) {
    let index_state = CorpusIndexStateStore::new(Arc::clone(storage));
    if index_state.state(id).expect("state").is_none() {
        index_state
            .advance(&CorpusIndexState {
                content_id: id.to_string(),
                revision: 1,
                digest: "planted".to_string(),
                index_version: 1,
                applied_cursor: None,
                updated_at_millis: NOW,
                operational_bitmap: 0,
            })
            .expect("advance");
    }
    index_state.soft_remove(id, NOW, true).expect("soft_remove");
    let state = index_state.state(id).expect("state").expect("row");
    assert!(state.is_removed() && state.is_shared_rows_retained());
}

pub(super) fn request(mode: GLKRecallMode, query: &str) -> GLKRecallRequest {
    GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        mode,
        GLKRecallScoring::Raw,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
    .with_query_text(query.to_string())
}

pub(super) fn recalled(coord: &EstateCoordinator, handle: &EstateHandle, mode: GLKRecallMode, query: &str) -> Vec<String> {
    coord
        .recall_scored(handle, request(mode, query), NOW + 1)
        .expect("recall_scored")
        .hits
        .into_iter()
        .map(|h| h.id)
        .collect()
}

/// The suite's instant in nanoseconds, the scheduler's clock in the signal test.
pub(super) const SIGNAL_T0_NANOS: i64 = NOW * 1_000_000;
pub(super) const NANOS_PER_SEC: i64 = 1_000_000_000;

/// Three drawers with `minilm-v6` vectors on the estate's shared VectorStore,
/// the first tombstoned in CorpusKit. Every vector is `Engram::ZERO`, so every
/// pair is a proximity candidate.
pub(super) fn plant_signal_drawers(coord: &EstateCoordinator, handle: &EstateHandle, storage: &Arc<dyn Storage>) -> Vec<String> {
    let store = coord.vector_store_for(handle).expect("vector store");
    let mut ids = Vec::new();
    for body in ["signal planted alpha", "signal planted beta", "signal planted gamma"] {
        let drawer = coord.capture(handle, frame(body, "tombstone-filter"), NOW).expect("capture");
        store.add_vector(&drawer.id, &Engram::ZERO, "minilm-v6", "v1", NOW).expect("add_vector");
        ids.push(drawer.id);
    }
    tombstone(&ids[0], storage);
    ids
}

/// The signal context every vector-similarity test emits under.
pub(super) fn signal_context() -> SchedulerSignalContext {
    SchedulerSignalContext {
        signal_id: SchedulerSignalID("vector-similarity-after-tombstone".to_string()),
        handle: "recall-tombstone-filter-estate".to_string(),
        now_nanos: SIGNAL_T0_NANOS,
        last_run_at_nanos: None,
    }
}

/// The `(a, b)` of every Associate emission.
pub(super) fn associate_pairs(emissions: &[SchedulerSignalEmission]) -> Vec<(String, String)> {
    emissions
        .iter()
        .filter_map(|emission| match emission {
            SchedulerSignalEmission::Associate(pair) => Some((pair.a.clone(), pair.b.clone())),
            _ => None,
        })
        .collect()
}

/// The `(title, detail)` of every Diagnostic emission.
pub(super) fn diagnostics(emissions: &[SchedulerSignalEmission]) -> Vec<(String, String)> {
    emissions
        .iter()
        .filter_map(|emission| match emission {
            SchedulerSignalEmission::Diagnostic(d) => Some((d.title.clone(), d.detail.clone())),
            _ => None,
        })
        .collect()
}

/// Whether any pair names `id`.
pub(super) fn names(pairs: &[(String, String)], id: &str) -> bool {
    pairs.iter().any(|(a, b)| a == id || b == id)
}

/// Whether the unordered pair `{x, y}` is present.
pub(super) fn has_live_pair(pairs: &[(String, String)], x: &str, y: &str) -> bool {
    pairs.iter().any(|(a, b)| (a == x && b == y) || (a == y && b == x))
}

/// A browse request (no query text) through the unionBest lane with an explicit
/// frontier. `frontier_k` is clamped to [64, 256], so `N = 64` is the floor.
pub(super) fn browse_request(limit: usize, frontier_k: usize) -> GLKRecallRequest {
    GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Raw,
        limit,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
    .with_frontier_k(frontier_k)
}

/// A tunnel from the browse anchor to a target. Each tunnel is filed at its own
/// instant, so the expansion's filed-order cap keeps the earlier ones.
pub(super) fn tunnel_frame(source_drawer_id: &str, target_drawer_id: &str, label: &str) -> TunnelCaptureFrame {
    let mut f = TunnelCaptureFrame::new("tombstone-filter", "tombstone-filter", "tombstone-filter", "tombstone-filter", label, "tombstone-filter");
    f.source_drawer_id = Some(source_drawer_id.to_string());
    f.target_drawer_id = Some(target_drawer_id.to_string());
    f
}

/// Capture `content` with `WriteMode::Impatient`, which ingests the drawer into
/// CorpusKit inline, so its BM25 row and its vector rows exist when the query
/// runs. A plain `capture` queues that encode and leaves the text lanes empty.
pub(super) fn capture_indexed(coord: &mut EstateCoordinator, handle: &EstateHandle, content: &str) -> String {
    coord
        .capture_with_mode(handle, frame(content, "tombstone-filter"), NOW, WriteMode::Impatient)
        .expect("capture indexed")
        .id
}

/// The failure-rule setup: a target and its live twin, both recalled before the
/// target is tombstoned in CorpusKit, then a filler capture so the next recall
/// fetches afresh. Returns the coordinator, handle, storage, failure flag, and
/// the target and twin ids.
pub(super) fn tombstoned_target_with_live_twin() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>, Arc<TombstoneFault>, String, String) {
    let (mut coord, handle, storage, armed) = provision_glk_estate_with_failing_tombstones();
    let target = capture_indexed(&mut coord, &handle, "quokka burrow target row");
    let twin = capture_indexed(&mut coord, &handle, "quokka burrow live twin row");

    let before = coord
        .recall_scored(&handle, request(GLKRecallMode::UnionBest, "quokka"), NOW + 1)
        .expect("recall before the tombstone");
    assert!(before.hits.iter().any(|h| h.id == target), "precondition: the target is recalled before the tombstone");

    tombstone(&target, &storage);
    // A tombstone written straight to CorpusKit moves no recall generation, so a
    // filler capture forces the next recall to fetch afresh.
    coord.capture(&handle, frame("unrelated filler row", "tombstone-filter"), NOW).expect("capture filler");
    (coord, handle, storage, armed, target, twin)
}

/// Two drawers captured with the given texts. The first is tombstoned in
/// CorpusKit with its vector rows kept, then a filler capture makes the next
/// recall fetch afresh. The caller arms the failure plan. Returns the
/// coordinator, handle, storage, plan, target id and twin id.
pub(super) fn tombstoned_pair(
    target_text: &str,
    twin_text: &str,
) -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>, Arc<TombstoneFault>, String, String) {
    let (mut coord, handle, storage, armed) = provision_glk_estate_with_failing_tombstones();
    let target = capture_indexed(&mut coord, &handle, target_text);
    let twin = capture_indexed(&mut coord, &handle, twin_text);
    tombstone(&target, &storage);
    coord.capture(&handle, frame("unrelated filler row", "tombstone-filter"), NOW).expect("capture filler");
    (coord, handle, storage, armed, target, twin)
}
