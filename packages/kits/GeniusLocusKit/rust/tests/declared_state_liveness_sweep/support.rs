// Shared setup for the declared-state liveness sweep pieces: the contract
// sets, the provisioned estate, the seeding helpers and the consolidation
// sweep fixtures G2 builds on.
// Past 150 lines: this folder's one setup file: the contract sets, the provisioned estate and the
// sweep fixtures every piece reads.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::{EstateCoordinator, EstateHandle, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use locus_kit::drawer_operational::{CaptureChannel, DrawerFeatureFlags};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use synapsekit::vector_store::VectorStore;
use uuid::Uuid;

/// Fixed timestamp in milliseconds-since-epoch.
pub(super) const NOW: i64 = 1_790_000_000_000;

/// The vague and similar query. Each seeded drawer carries this exact text so
/// the structural fingerprint of the drawer equals the query fingerprint.
///
/// The default distillation extractor reads entities only: capitalised words
/// at index 1 or later. The text needs at least one such word, or its
/// fingerprint is zero and `vague_recall` returns before probing the lane.
/// "Project" is sentence-initial and does not count; "Falcon" and "Maria" do.
pub(super) const QUERY: &str = "Project Falcon rollout checklist owner Maria";

/// Superseded raw (`State::Superseded`).
pub(super) const SUPERSEDED: i64 = 16;

/// `DrawerFeatureFlags::IS_VAGUE` is the operational bit that marks a vague item.
pub(super) const VAGUE: i64 = DrawerFeatureFlags::IS_VAGUE;

pub(super) fn raws() -> std::ops::Range<i64> {
    0..64
}

/// Contract Cluster A: the declared live raws.
pub(super) fn cluster_a() -> BTreeSet<i64> {
    BTreeSet::from([0, 1, 2, 3])
}

/// Panics with the raws the observed set adds or drops against the contract.
pub(super) fn assert_live_set(group: &str, observed: &BTreeSet<i64>, expected: &BTreeSet<i64>) {
    let extra: Vec<i64> = observed.difference(expected).copied().collect();
    let missing: Vec<i64> = expected.difference(observed).copied().collect();
    assert_eq!(
        observed, expected,
        "{group}: observed live raws disagree with the contract. \
         Admitted but not in contract: {extra:?}. In contract but not admitted: {missing:?}."
    );
}

/// Provisions a GLK estate with the two shared lanes the readers probe: a
/// separate VectorStore (the structural fingerprint lane `vague_recall` reads)
/// and the attached CorpusContentEngine provisioning registers over the
/// estate's storage (the float lane `similar_recall` reads). Without a
/// registered VectorStore, `write_structural_fingerprint` writes nothing and
/// `vague_recall` returns empty, so an empty answer would not be evidence
/// about the raw under test.
pub(super) fn provisioned(tag: &str) -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let shared: Arc<dyn Storage> = storage.clone();
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(storage, NOW, None).expect("drawer store"),
    );
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            shared.clone(),
            None,
            OwnerCredentials::new(tag),
            EstateProvisionParams {
                estate_name: "Declared State Liveness Sweep".to_string(),
                kind: EstateKind::Glk,
                zoom_window_low: 0,
                zoom_window_high: 999,
                framework_profile: "Test".to_string(),
                sync_mode: SyncMode::None,
                lifetime: EstateLifetime::Durable,
            },
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision");
    let vs_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    coord.register_vector_store(
        &handle,
        Arc::new(VectorStore::open(vs_storage).expect("VectorStore::open")),
    );
    (coord, handle, shared)
}

/// Indexes one captured drawer's content on the float lane through the
/// estate's registered corpus. `similar_recall` reads this lane only, so a
/// drawer that is not indexed here is absent from the lane for every raw.
pub(super) fn index_float_lane(coord: &EstateCoordinator, handle: &EstateHandle, id: &str) {
    let corpus = coord.corpus_for(handle).expect("corpus registered by provisioning");
    assert!(corpus.index_content(id, NOW).expect("index"), "captured drawer {id} must index on the float lane");
}

/// Captures a drawer, then writes its adjective and operational bitmaps.
/// The state raw is the low six bits of `adjective`; the sensitivity tier sits
/// at bit 6 and up (`AdjectiveSensitivity::raw_value() << 6`).
pub(super) fn seed(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    storage: &Arc<dyn Storage>,
    body: &str,
    adjective: i64,
    operational: i64,
) -> String {
    let frame = CaptureFrame::new(
        body,
        CaptureChannel::Typed,
        "inbox",
        LatticeAnchor::udc("000"),
        "declared-state-sweep",
        "test-model-v1",
    );
    // The readers consume source state and explicitly seeded lanes, not intake enrichment.
    let id = coord.estate_for(handle).expect("estate").capture(frame, NOW).expect("capture").id;
    storage
        .row_store()
        .update(
            "drawers",
            BTreeMap::from([
                ("adjectiveBitmap".to_string(), TypedValue::Bitmap(adjective)),
                ("operationalBitmap".to_string(), TypedValue::Bitmap(operational)),
            ]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.clone())),
        )
        .expect("seed drawer bitmaps");
    id
}

// MARK: - G2 shared fixtures: consolidation sweep (vague fold targets)

/// Epoch-millisecond clock and day offset for consolidation sweep fixtures.
pub(super) const SWEEP_NOW: i64 = 1_700_000_000_000;
pub(super) const DAY: i64 = 86_400_000;

/// Body shared by the candidate and the vague target, so both fingerprint
/// identically and the pairwise Hamming distance is 0. It carries capitalised
/// words at index 1 or later, so the fingerprint is non-zero.
pub(super) const SWEEP_BODY: &str = "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.";

/// Opens an estate that carries the structural fingerprint lane the sweep reads.
/// The same open-without-provision shape as `open_one` in `sensitivity_inheritance_consolidation_tests/support.rs`.
pub(super) fn open_sweep_estate() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let shared: Arc<dyn Storage> = storage.clone();
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(storage, SWEEP_NOW, None).expect("drawer store"),
    );
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("declared-state-sweep"), 0, 100)
        .expect("open estate");
    let vs_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    coord.register_vector_store(
        &handle,
        Arc::new(VectorStore::open(vs_storage).expect("VectorStore::open")),
    );
    (coord, handle, shared)
}

/// Captures one drawer at `at` (epoch milliseconds) and writes its bitmaps. The state
/// raw is the low six bits of `adjective`; `operational` is the full operational
/// bitmap, so `DrawerFeatureFlags::IS_VAGUE` marks the drawer as a vague item.
pub(super) fn capture_sweep_drawer(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    storage: &Arc<dyn Storage>,
    body: &str,
    at: i64,
    adjective: i64,
    operational: i64,
) -> String {
    let frame = CaptureFrame::new(
        body,
        CaptureChannel::Typed,
        "inbox",
        LatticeAnchor::udc("000"),
        "declared-state-sweep",
        "test-model-v1",
    );
    let id = coord.estate_for(handle).expect("estate").capture(frame, at).expect("capture").id;
    set_drawer_bitmaps(storage, &id, adjective, operational);
    id
}

/// Writes a stored drawer's adjective and operational bitmaps. The state raw is
/// the low six bits of `adjective`.
pub(super) fn set_drawer_bitmaps(storage: &Arc<dyn Storage>, id: &str, adjective: i64, operational: i64) {
    storage
        .row_store()
        .update(
            "drawers",
            BTreeMap::from([
                ("adjectiveBitmap".to_string(), TypedValue::Bitmap(adjective)),
                ("operationalBitmap".to_string(), TypedValue::Bitmap(operational)),
            ]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_string())),
        )
        .expect("seed sweep drawer bitmaps");
}

/// Writes the structural fingerprint lane entry for every drawer with content,
/// the encode rider's per-drawer work applied estate-wide.
pub(super) fn fingerprint_sweep_estate(coord: &EstateCoordinator, handle: &EstateHandle, now: i64) {
    let estate = coord.estate_for(handle).expect("estate");
    for d in estate.all_drawers().expect("all_drawers") {
        if !d.content.is_empty() {
            coord
                .write_structural_fingerprint(handle, &d.id, &d.content, now)
                .expect("write_structural_fingerprint");
        }
    }
}

/// The clock at which the first sweep creates the vague item (aged, 91 days after
/// the drawers were filed).
pub(super) const FIRST_SWEEP: i64 = SWEEP_NOW + 91 * DAY;
