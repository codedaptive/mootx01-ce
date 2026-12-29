// codechi:test rit
//! Governor registration must carry the estate's Corpus tombstones into both
//! sides of the vector-similarity pass, without suppressing live associations.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use corpus_kit::corpus::EmbeddingModelConfig;
use corpus_kit::index_state_store::CorpusIndexState;
use engram_lib::Engram;
use genius_locus_kit::coordinator::{
    EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
};
use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use genius_locus_kit::SchedulerSignalRouteOutcome as RouteOutcome;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use neuron_kit::autonomic_governor::AutonomicGovernor;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000;

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "neuron-recall-tombstone-{}-{}", std::process::id(), Uuid::new_v4()
        ));
        std::fs::create_dir_all(path.join("pool")).expect("isolated test pool");
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn unordered_pair(a: &str, b: &str) -> (String, String) {
    if a <= b { (a.into(), b.into()) } else { (b.into(), a.into()) }
}

#[test]
fn governor_default_vector_similarity_excludes_tombstoned_probes_and_neighbours() {
    let scratch = Scratch::new();
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let EstateDatabaseState::New(new_database) = classify(storage.as_ref()).expect("classify fresh storage") else {
        panic!("a fresh in-memory storage classifies as new");
    };
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).expect("drawer store"),
    );
    let storage: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let handle = coord.provision(
        new_database, Arc::clone(&store), Arc::clone(&storage), None,
        OwnerCredentials::new("owner-neuron-tombstone-filter"),
        EstateProvisionParams {
            estate_name: "Neuron tombstone filter".into(),
            kind: EstateKind::Glk,
            zoom_window_low: 1,
            zoom_window_high: 10,
            framework_profile: "KnowledgeWork".into(),
            sync_mode: SyncMode::None,
            lifetime: EstateLifetime::Ephemeral,
        },
        vec![EmbeddingModelConfig::Deterministic],
    ).expect("provision GLK estate");
    assert!(coord.corpus_for(&handle).is_some(), "real Corpus stays registered");
    let state = coord.corpus_index_state_for(&handle)
        .expect("coordinator must hold actual Corpus index state");
    let vectors = coord.vector_store_for(&handle).expect("registered vector store");
    let mut ids = Vec::new();
    for body in ["live alpha", "live beta", "victim gamma"] {
        let frame = CaptureFrame::new(
            body, CaptureChannel::Typed, "neuron-tombstone-filter",
            LatticeAnchor::udc("000"), "neuron-tests", "test-model-v1",
        );
        let drawer = coord.capture(&handle, frame, NOW).expect("capture drawer");
        vectors.add_vector(&drawer.id, &Engram::ZERO, "minilm-v6", "v1", NOW)
            .expect("plant identical similarity vector");
        ids.push(drawer.id);
    }
    let (a, b, victim) = (&ids[0], &ids[1], &ids[2]);
    if state.state(victim).expect("read victim state").is_none() {
        state.advance(&CorpusIndexState {
            content_id: victim.clone(), revision: 1, digest: "planted".into(),
            index_version: 1, applied_cursor: None, updated_at_millis: NOW,
            operational_bitmap: 0,
        }).expect("ensure victim index-state row");
    }
    state.soft_remove(victim, NOW, true).expect("tombstone with shared rows retained");
    let removed = state.state(victim).expect("read tombstone").expect("victim row");
    assert!(removed.is_removed() && removed.is_shared_rows_retained());
    assert_eq!(vectors.get_vector(victim, "minilm-v6").expect("raw victim vector"), Some(Engram::ZERO));
    assert!(store.all_associations().expect("initial associations").is_empty(),
        "tombstone precedes the first signal fire and any association");

    // No coordinator guard survives registration or dispatch: the real dispatcher
    // must acquire the same coordinator to persist Associate frames.
    let coord = Arc::new(Mutex::new(coord));
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        Arc::clone(&coord), handle, 300_000, None, 0,
        scratch.0.join("pool"), scratch.0.join("WordClassTable.json"),
    );
    let now = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let registered = governor.register_default_standing_signals(
        "minilm-v6", now,
        None, None, None, None, None, None, None, None, None, None, None, None,
    ).expect("register governor defaults");
    let signal_id = &registered.iter().find(|(name, _)| name == "vector-similarity")
        .expect("registered vector-similarity").1;
    governor.signal_request_fire(signal_id, now).expect("fire vector-similarity");
    let reports = governor.signal_status();
    let report = reports.iter().find(|r| &r.signal_id == signal_id).expect("signal report");
    let summaries: Vec<_> = report.recent_diagnostics.iter()
        .filter(|d| d.title == "vector_similarity.scan.summary").collect();
    assert_eq!(summaries.len(), 1, "one successful scan summary: {:?}", report.recent_diagnostics);
    assert!(summaries[0].detail.starts_with("5-minute proximity pass found "),
        "scan must succeed, not report a read failure: {:?}", summaries[0]);
    assert!(report.recent_outcomes.iter().any(|o|
        matches!(o, RouteOutcome::Routed { verb } if verb == "associate")),
        "a real Associate must route: {:?}", report.recent_outcomes);
    assert!(report.recent_outcomes.iter().all(|o|
        !matches!(o, RouteOutcome::RouteFailed { .. } | RouteOutcome::RoutedButVerbStubbed { .. })),
        "no failed or stubbed routing: {:?}", report.recent_outcomes);

    let associations = store.all_associations().expect("persisted associations");
    let planted: BTreeSet<_> = ids.iter().map(String::as_str).collect();
    let pairs: BTreeSet<_> = associations.iter().filter_map(|edge| {
        let source = edge.source_drawer_id.as_deref()?;
        let target = edge.target_drawer_id.as_deref()?;
        (planted.contains(source) && planted.contains(target))
            .then(|| unordered_pair(source, target))
    }).collect();
    assert!(pairs.contains(&unordered_pair(a, b)),
        "live A/B association must persist, not an empty scan: {pairs:?}");
    assert!(associations.iter().all(|edge|
        edge.source_drawer_id.as_deref() != Some(victim.as_str())
            && edge.target_drawer_id.as_deref() != Some(victim.as_str())),
        "no persisted association may name tombstoned V={victim}; planted pairs={pairs:?}");
    assert_eq!(pairs, BTreeSet::from([unordered_pair(a, b)]),
        "the exact planted unordered pair set is live A/B only");
}
