// codechi:test rit
//! The basis retrain is visible (GLK-RETRAIN-VISIBLE-01), twin of Swift
//! `RetrainSpanTests`: `reindex_corpus` opens the derived-rebuild span for
//! its length and closes it on every exit path, records each progress
//! report for `moot_rebuild_status`, hands the report to the host's
//! observer, and drops the report when the span closes. A span is closed
//! with the token its open returned, so a close from a run that outlived an
//! estate close leaves the reopened estate's span open. Before 2026-09-25
//! only the `moot_reindex` backfill opened a span on this port, so a driver
//! waiting on the rebuild status stopped the serve mid-retrain.

use std::sync::{Arc, Mutex};

use corpus_kit::corpus::EmbeddingModelConfig;
use corpus_kit::RetrainingPhase;
use genius_locus_kit::coordinator::{
    EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, RebuildProgress, SyncMode,
};
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

const ROOM: &str = "retrain-span";

pub(crate) fn provision() -> (EstateCoordinator, EstateHandle) {
    let (coord, handle, _) = provision_with_store();
    (coord, handle)
}

/// `provision`, also returning the drawer store so a test can reopen the
/// same estate into the same coordinator.
pub(crate) fn provision_with_store() -> (EstateCoordinator, EstateHandle, Arc<dyn DrawerStore>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), 1_750_000_000_000, None).unwrap());
    let storage_dyn: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let params = EstateProvisionParams {
        estate_name: "Retrain Span Test Estate".to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };
    let handle = coord
        .provision(new_database, Arc::clone(&store), storage_dyn, None, OwnerCredentials::new("retrain-span"), params,
            vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");
    (coord, handle, store)
}

fn frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(content, CaptureChannel::Typed, ROOM, LatticeAnchor::udc("000"), "retrain-span-tests", "minilm-v6")
}

#[test]
fn empty_reindex_leaves_only_retrain_basis_draining() {
    use genius_locus_kit::coordinator::DrainStatus;
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_storage(
        storage, 1_750_000_000_000, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, OwnerCredentials::new("empty-retrain"), 1, 10).unwrap();
    assert!(coord.estate_for(&handle).unwrap().all_drawers().unwrap().is_empty());
    let corpus = crate::attached_corpus::attached_corpus(&coord, &handle, corpus_kit_providers::default_ensemble());
    assert_eq!(corpus.count().unwrap(), 0);
    crate::attached_corpus::register_attached(&mut coord, &handle, corpus);
    coord.reindex_corpus(&handle, 1_750_000_001_000).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let statuses = loop {
        let statuses = coord.drain_statuses_at(&handle, model_runtime_kit::now_millis()).unwrap();
        if statuses.iter().filter(|lane| lane.name != DrainStatus::RETRAIN_BASIS_NAME).all(|lane| lane.pending == 0)
            || std::time::Instant::now() >= deadline { break statuses; }
        std::thread::yield_now();
    };
    for lane in &statuses {
        if lane.name != DrainStatus::RETRAIN_BASIS_NAME { assert_eq!(lane.pending, 0, "{}", lane.name); }
    }
    let basis = statuses.iter().find(|lane| lane.name == DrainStatus::RETRAIN_BASIS_NAME).unwrap();
    assert_eq!(basis.pending, 1);
    assert!(basis.is_draining());
}

#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn retrain_opens_the_span_reports_progress_and_closes_it() {
    let (mut coord, handle) = provision();
    let t0: i64 = substrate_types::epoch_millis::epoch_millis_from_secs(queuekit::wall_now_secs());
    let frames: Vec<CaptureFrame> = (0..12)
        .map(|i| frame(&format!("Retrain span note {i}: the basis is learned from every document.")))
        .collect();
    coord.capture_batch(&handle, frames, t0 + 1_000).expect("batch");

    // The host observer sees every report; the kit records the latest one.
    let seen: Arc<Mutex<Vec<RebuildProgress>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    coord.set_rebuild_progress_observer(&handle, Some(Arc::new(move |p: &RebuildProgress| {
        sink.lock().unwrap().push(p.clone());
    })));

    assert!(!coord.derived_rebuild_active(&handle), "no span before the retrain");
    assert!(coord.derived_rebuild_progress(&handle).is_none());

    let completed = coord.reindex_corpus(&handle, t0 + 2_000).expect("retrain");
    assert!(completed, "a full retrain, no backstop reached");

    assert!(!coord.derived_rebuild_active(&handle), "the span closes when the retrain returns");
    assert!(coord.derived_rebuild_progress(&handle).is_none(), "closing the span drops the report");

    let seen = seen.lock().unwrap();
    assert!(!seen.is_empty(), "the observer saw the retrain's reports");
    assert_eq!(seen.first().map(|p| p.phase), Some(RetrainingPhase::Training));
    // A deterministic model has no trainable basis, so there is no publish
    // report: the last report is the re-embed tail at done == total. With a
    // trainable model the last report is `Publishing` (CorpusKit's own test).
    let last = seen.last().unwrap();
    assert!(matches!(last.phase, RetrainingPhase::ReEmbedding | RetrainingPhase::Publishing));
    assert_eq!(last.done, last.total);
    let totals: std::collections::HashSet<usize> = seen.iter().map(|p| p.total).collect();
    assert!(totals.len() == 1 && *totals.iter().next().unwrap() >= 12, "one document total, at least the 12 captured: {totals:?}");
    assert!(seen.windows(2).all(|w| w[0].done <= w[1].done), "done never goes backwards");
}

#[test]
fn reindex_runs_queued_provider_training() {
    use genius_locus_kit::brain::duty_queue::{DutyKind, RetrainBasisReason};
    const NOW: i64 = 1_750_000_001_000;
    type Run = fn(&mut EstateCoordinator, &EstateHandle);
    let rows: [(&str, Vec<EmbeddingModelConfig>, Run, bool); 3] = [
        ("no reindex", vec![EmbeddingModelConfig::Deterministic], |_, _| {}, true),
        ("completed reindex", vec![EmbeddingModelConfig::Deterministic],
            |coord, handle| assert!(coord.reindex_corpus(handle, NOW).unwrap()), false),
        ("retrain-basis duty", corpus_kit_providers::default_ensemble(), |coord, handle| {
            assert!(coord.corpus_handle(handle).unwrap().basis_retrain_owed().unwrap(), "the duty row owes a basis retrain");
            assert!(coord.enqueue_retrain_basis(handle, RetrainBasisReason::CensusDebt, NOW).unwrap());
            assert_eq!(coord.drain_duty(handle, DutyKind::RetrainBasis, NOW).unwrap().units_paid, 1);
        }, false),
    ];
    for (case, models, run, pending) in rows {
        let (mut coord, handle) = provision();
        let corpus = crate::attached_corpus::attached_corpus(&coord, &handle, models);
        crate::attached_corpus::register_attached(&mut coord, &handle, Arc::clone(&corpus));
        run(&mut coord, &handle);
        assert_eq!(corpus.run_provider_train_duty(NOW + 1_000).unwrap(), pending, "{case}");
    }
}

#[test]
fn degraded_retrain_runs_queued_provider_training() {
    use genius_locus_kit::brain::duty_queue::{DutyKind, RetrainBasisReason};
    const NOW: i64 = 1_750_000_001_000;
    let (mut coord, handle) = provision();
    let corpus = crate::attached_corpus::attached_corpus(&coord, &handle, corpus_kit_providers::default_ensemble());
    crate::attached_corpus::register_attached(&mut coord, &handle, Arc::clone(&corpus));
    assert!(corpus.provider_train_owed().unwrap(), "provisioning queued a provider-train job");
    coord.set_retraining_budget_override(Some(corpus_kit::RetrainingBudget::new(1, usize::MAX, None)));
    assert!(!coord.reindex_corpus(&handle, NOW).unwrap(), "the document limit keeps the serving basis");
    assert!(!corpus.run_provider_train_duty(NOW + 1_000).unwrap(), "no provider-train job is left queued");
    assert!(!corpus.basis_retrain_owed().unwrap(), "the provider training trained the basis");
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RetrainBasis, NOW).unwrap(), 1, "the degraded retrain stays owed");
    coord.set_retraining_budget_override(None);
    assert!(coord.enqueue_retrain_basis(&handle, RetrainBasisReason::CensusDebt, NOW).unwrap());
    let report = coord.drain_duty(&handle, DutyKind::RetrainBasis, NOW).unwrap();
    assert_eq!((report.units_paid, report.remaining_debt), (1, 0), "a completed retrain settles the degraded one");
}

#[test]
fn span_depth_nests_and_progress_survives_until_the_last_close() {
    let (coord, handle) = provision();
    let outer = coord.open_derived_rebuild_span(&handle);
    let inner = coord.open_derived_rebuild_span(&handle);
    coord.record_rebuild_progress(&handle, RebuildProgress {
        phase: RetrainingPhase::ReEmbedding, model_id: "lsa-v1".to_string(), done: 500, total: 1_000,
    });
    assert!(coord.derived_rebuild_active(&handle));
    coord.close_derived_rebuild_span(&handle, inner);
    assert!(coord.derived_rebuild_active(&handle), "one span still open");
    assert_eq!(coord.derived_rebuild_progress(&handle).map(|p| p.done), Some(500));
    coord.close_derived_rebuild_span(&handle, outer);
    assert!(!coord.derived_rebuild_active(&handle));
    assert!(coord.derived_rebuild_progress(&handle).is_none());
    // A clear observer is a no-op sink.
    coord.set_rebuild_progress_observer(&handle, None);
    coord.record_rebuild_progress(&handle, RebuildProgress {
        phase: RetrainingPhase::Training, model_id: String::new(), done: 0, total: 0,
    });
}

#[test]
fn span_close_with_none_open_saturates_and_a_later_open_is_reported() {
    // Twin of Swift `spanCloseWithNoneOpenSaturates`. A token closed twice
    // closes a span the estate no longer holds: the depth stays at 0 rather
    // than wrapping or going negative, so the next open is reported.
    let (coord, handle) = provision();
    let span = coord.open_derived_rebuild_span(&handle);
    coord.close_derived_rebuild_span(&handle, span);
    coord.close_derived_rebuild_span(&handle, span);
    assert!(!coord.derived_rebuild_active(&handle), "depth 0 after a close with no open span");
    let later = coord.open_derived_rebuild_span(&handle);
    assert!(coord.derived_rebuild_active(&handle), "a later open is reported");
    coord.close_derived_rebuild_span(&handle, later);
    assert!(!coord.derived_rebuild_active(&handle));
}

#[test]
fn a_span_close_from_before_an_estate_close_leaves_the_reopened_estates_span_open() {
    // Twin of Swift `staleSpanCloseAfterReopenIsIgnored`. A background run
    // (the above-cap JSON import backfill) opens its span, and the estate
    // closes while it runs.
    let (mut coord, handle, store) = provision_with_store();
    let stale = coord.open_derived_rebuild_span(&handle);
    coord.close(&handle).expect("close");

    let reopened = coord
        .open(Arc::clone(&store), OwnerCredentials::new("retrain-span"), 1, 10)
        .expect("reopen");
    assert_eq!(reopened, handle, "precondition: handles are equal across reopens");
    let current = coord.open_derived_rebuild_span(&reopened);
    assert_ne!(current, stale, "precondition: the reopened estate's span carries a new generation");

    // The stale run finishes and closes its span.
    coord.close_derived_rebuild_span(&reopened, stale);

    // The guard: `close_derived_rebuild_span` ignores a token whose
    // generation is not the estate's (`derived_rebuild_generations`), and
    // `close` drops the generation. Without either, the stale close takes
    // the new span's count and the reopened estate reads idle while its own
    // run is still going.
    assert!(coord.derived_rebuild_active(&reopened), "the new span is still active after the stale close");
    coord.close_derived_rebuild_span(&reopened, current);
    assert!(!coord.derived_rebuild_active(&reopened));
}

#[test]
fn a_span_opened_on_a_closed_handle_cannot_close_the_reopened_estates_span() {
    // Twin of Swift `spanOpenedOnAClosedHandleCannotCloseTheReopenedSpan`.
    let (mut coord, handle, store) = provision_with_store();
    coord.close(&handle).expect("close");

    // A run that reached its span after the close (the governor's retrain
    // or fact-vector duty, after it released its snapshot lock) opens a span
    // on the closed handle.
    let stale = coord.open_derived_rebuild_span(&handle);
    assert!(!coord.derived_rebuild_active(&handle), "no span opens on a handle that is not open");

    let reopened = coord
        .open(Arc::clone(&store), OwnerCredentials::new("retrain-span"), 1, 10)
        .expect("reopen");
    assert_eq!(reopened, handle, "precondition: handles are equal across reopens");
    let current = coord.open_derived_rebuild_span(&reopened);

    // The stale run finishes and closes its span.
    coord.close_derived_rebuild_span(&reopened, stale);

    // The guard: the open assigns a fresh generation and
    // `open_derived_rebuild_span` on a handle that is not open returns
    // generation 0, which no open assigns. Were the closed-handle open to
    // create the generation and the open keep it, the reopened estate's span
    // would carry the stale token's generation and this close would take its
    // count.
    assert!(coord.derived_rebuild_active(&reopened), "the new span is still active after the stale close");
    coord.close_derived_rebuild_span(&reopened, current);
    assert!(!coord.derived_rebuild_active(&reopened));
}

/// The serving transport decides whether an import tail queues the retrain:
/// nothing on a stdio serve (the default), the retrain-basis duty on the
/// resident. Twin of Swift `RetrainSpanTests.transportDecidesTheRequest`.
#[test]
fn transport_decides_whether_an_import_tail_queues_the_retrain() {
    use genius_locus_kit::brain::duty_queue::DutyKind;
    use genius_locus_kit::coordinator::ServeTransport;
    let (coord, handle) = provision();
    let now: i64 = substrate_types::epoch_millis::epoch_millis_from_secs(queuekit::wall_now_secs());
    assert_eq!(coord.serve_transport(&handle), ServeTransport::Stdio, "stdio until the resident declares itself");
    assert!(!coord.request_retrain_if_resident(&handle, now), "a stdio serve queues nothing");
    assert!(coord.claim_duty_jobs(&handle, DutyKind::RetrainBasis, now).unwrap().is_empty());
    coord.set_serve_transport(&handle, ServeTransport::Resident);
    assert!(coord.request_retrain_if_resident(&handle, now), "the resident queues the retrain-basis duty");
    assert!(!coord.claim_duty_jobs(&handle, DutyKind::RetrainBasis, now).unwrap().is_empty());
}
