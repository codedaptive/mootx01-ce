// codechi:test rit
use std::sync::Arc;
use genius_locus_kit::{SchedulerNoopDispatcher, SchedulerSignalRouteOutcome as SignalRouteOutcome, SchedulerSignalTrigger as SignalTrigger, SerialLaneScheduler, VectorSimilaritySignal};
use persistence_kit::inmemory::InMemoryStorage;
use queuekit::{PersistenceKitBackend, QueueBackend, QueueKit};
use substrate_types::hlc::HLCGenerator;
use uuid::Uuid;

use super::support::{provision_glk_estate, SIGNAL_T0_NANOS, NANOS_PER_SEC, plant_signal_drawers, signal_context, associate_pairs, names, has_live_pair};

// MARK: - VectorSimilaritySignal

/// A scheduler on a fresh in-memory signals queue, as the standing-signal tests use.
fn signals_queue() -> (QueueKit<Box<dyn QueueBackend>>, HLCGenerator) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    PersistenceKitBackend::open_schema(storage.as_ref()).expect("InMemoryStorage open_schema cannot fail");
    let backend = PersistenceKitBackend::new(storage);
    let queue: QueueKit<Box<dyn QueueBackend>> = QueueKit::new(Box::new(backend) as Box<dyn QueueBackend>);
    (queue, HLCGenerator::new(1))
}

/// Register `spec`, tick past its cadence, and return its report.
fn fire_signal(spec: genius_locus_kit::SchedulerSignalSpec) -> genius_locus_kit::SchedulerSignalReport {
    let cadence = match &spec.trigger {
        SignalTrigger::Interval { seconds } => seconds.as_secs(),
        _ => panic!("vector similarity is interval-driven"),
    };
    let (queue, hlc) = signals_queue();
    let mut scheduler = SerialLaneScheduler::new(
        "recall-tombstone-filter".to_string(),
        SchedulerNoopDispatcher,
        queue,
        None,
        hlc,
    );
    let id = scheduler.register(spec, SIGNAL_T0_NANOS);
    scheduler.tick(SIGNAL_T0_NANOS + (cadence as i64 + 1) * NANOS_PER_SEC).expect("tick");
    scheduler
        .report()
        .into_iter()
        .find(|r| r.signal_id == id)
        .expect("registered signal appears in the report")
}

/// `VectorSimilaritySignal`, given the estate's CorpusKit index state, drops a
/// drawer tombstoned in CorpusKit on both sides of its pass: the probe sample
/// (`live_ids` over `recent_item_ids`) and the neighbour read
/// (`LiveContentFilter::new(index_state)`). No pair naming the tombstoned
/// drawer emits; the live pair still emits, through the emit closure and
/// through a scheduler fire.
#[test]
fn vector_similarity_pass_skips_tombstoned_drawer() {
    let (coord, handle, storage) = provision_glk_estate();
    let store = coord.vector_store_for(&handle).expect("vector store");
    let ids = plant_signal_drawers(&coord, &handle, &storage);
    let index_state = coord.corpus_index_state_for(&handle);
    assert!(index_state.is_some(), "a GLK estate registers its CorpusKit index state");

    let spec = || {
        VectorSimilaritySignal::spec(
            Arc::clone(&store),
            "minilm-v6".to_string(),
            VectorSimilaritySignal::DEFAULT_PROXIMITY_THRESHOLD,
            VectorSimilaritySignal::DEFAULT_PROBE_LIMIT,
            None,
            index_state.clone(),
            None,
        )
    };
    let pairs = associate_pairs(&(spec().emit)(&signal_context()));
    assert!(has_live_pair(&pairs, &ids[1], &ids[2]), "the live pair still emits an Associate frame: {pairs:?}");
    // The tombstoned drawer leaves the pass on both sides, so no pair names it.
    assert!(!names(&pairs, &ids[0]), "no pair names the tombstoned drawer: {pairs:?}");

    let report = fire_signal(spec());
    assert_eq!(report.name, "vector-similarity");
    let associated = report.recent_outcomes.iter().any(|o| {
        matches!(
            o,
            SignalRouteOutcome::Routed { verb }
            | SignalRouteOutcome::RoutedButVerbStubbed { verb }
            if verb == "associate"
        )
    });
    assert!(associated, "the scheduler routes the Associate frames: {:?}", report.recent_outcomes);
}

/// With no index state the signal filters nothing: a pair naming the drawer
/// tombstoned in CorpusKit still emits (`LiveContentFilter::new(None)`).
#[test]
fn vector_similarity_without_index_state_emits_tombstoned_pair() {
    let (coord, handle, storage) = provision_glk_estate();
    let store = coord.vector_store_for(&handle).expect("vector store");
    let ids = plant_signal_drawers(&coord, &handle, &storage);

    let spec = VectorSimilaritySignal::spec(
        Arc::clone(&store),
        "minilm-v6".to_string(),
        VectorSimilaritySignal::DEFAULT_PROXIMITY_THRESHOLD,
        VectorSimilaritySignal::DEFAULT_PROBE_LIMIT,
        None,
        None,
        None,
    );
    let pairs = associate_pairs(&(spec.emit)(&signal_context()));
    assert!(has_live_pair(&pairs, &ids[1], &ids[2]), "the live pair emits: {pairs:?}");
    assert!(names(&pairs, &ids[0]), "without index state a pair naming the tombstoned drawer emits: {pairs:?}");
}

/// The default standing-signal factory forwards the index state to the
/// "vector-similarity" spec, so the shipped spec drops the tombstoned pair.
#[test]
fn default_specs_vector_similarity_drops_tombstoned_pair() {
    let (coord, handle, storage) = provision_glk_estate();
    let store = coord.vector_store_for(&handle).expect("vector store");
    let ids = plant_signal_drawers(&coord, &handle, &storage);
    let index_state = coord.corpus_index_state_for(&handle).expect("index state");

    let specs = genius_locus_kit::default_standing_signal_specs(
        Arc::clone(&store),
        "minilm-v6",
        None,
        Some(index_state),
        None, None, None, None, None, None, None, None, None, None, None, None,
    );
    let spec = specs
        .into_iter()
        .find(|s| s.name == "vector-similarity")
        .expect("the default set carries vector-similarity");
    let pairs = associate_pairs(&(spec.emit)(&signal_context()));
    assert!(has_live_pair(&pairs, &ids[1], &ids[2]), "the live pair emits: {pairs:?}");
    assert!(!names(&pairs, &ids[0]), "the shipped spec drops the tombstoned pair: {pairs:?}");
}
