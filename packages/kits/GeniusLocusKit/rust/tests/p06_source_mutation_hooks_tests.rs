// codechi:test rit
use std::sync::Arc;
use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage, TypedValue};
use uuid::Uuid;

#[test]
fn capture_withdraw_and_move_maintain_source_references() {
    let now = 1_790_000_100_000;
    let mut coordinator = EstateCoordinator::new();
    let shared = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory)));
    let estate: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_storage(shared.clone(), now, None).unwrap());
    let handle = coordinator.open(estate, OwnerCredentials::new("source-hook-test"), 0, 100).unwrap();
    let backing: Arc<dyn Storage> = shared;
    let corpus = attached_corpus(&coordinator, &handle, vec![EmbeddingModelConfig::Deterministic]);
    backing.migrate(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration()).unwrap();
    register_attached(&mut coordinator, &handle, corpus);
    let mut drawers = Vec::new();
    for text in ["alpha beta gamma", "beta gamma delta", "gamma delta epsilon"] {
        let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, "notes",
            LatticeAnchor::udc("100"), "source-hook-test", "deterministic");
        frame.wing = Some("First".into());
        // Corpus registration installs the transaction observer on this estate;
        // source-reference maintenance does not consume SSC enrichment.
        drawers.push(coordinator.estate_for(&handle).unwrap().capture(frame, now).unwrap());
    }
    let references = || backing.row_store().query("corpus_provider_count_references", None, &[], None, None).unwrap();
    let captured = references();
    assert_eq!(captured.len(), 3);
    let old_model = captured.iter().find(|row| row.get("content_id") == Some(&TypedValue::Text(drawers[1].id.clone())))
        .unwrap().get("model_id").cloned().unwrap();
    // Imported Swift nodes use uppercase UUID text. The transaction observer
    // must resolve these too, just as NodeStore does, without estate re-entry.
    let node_rows = backing.row_store().query("nodes", None, &[], None, None).unwrap();
    for row in node_rows {
        let Some(TypedValue::Text(id)) = row.get("id") else { continue; };
        let mut values = std::collections::BTreeMap::new();
        values.insert("id".into(), TypedValue::Text(id.to_uppercase()));
        if let Some(TypedValue::Text(parent)) = row.get("parent_id") {
            values.insert("parent_id".into(), TypedValue::Text(parent.to_uppercase()));
        }
        backing.row_store().update("nodes", values, &persistence_kit::StoragePredicate::Eq(
            persistence_kit::Column::new("nodes", "id"), TypedValue::Text(id.clone()))).unwrap();
    }
    coordinator.withdraw(&handle, &drawers[0].id, Some("obsolete"), now + 1).unwrap();
    let withdrawn = references();
    assert_eq!(withdrawn.len(), 2);
    assert!(!withdrawn.iter().any(|row| row.get("content_id") == Some(&TypedValue::Text(drawers[0].id.clone()))));
    coordinator.reanchor_at(&handle, &drawers[1].id, Some("notes"), Some("Second"), None, now + 2).unwrap();
    let moved = references();
    assert_eq!(moved.len(), 2);
    let new_model = moved.iter().find(|row| row.get("content_id") == Some(&TypedValue::Text(drawers[1].id.clone())))
        .unwrap().get("model_id").cloned().unwrap();
    assert_ne!(new_model, old_model);
}


#[test]
fn failed_source_transaction_rolls_back_ppmi_counts() {
    use corpus_kit_providers::wing_lexicon_store::{WingLexiconChange, WingLexiconDocument, WingLexiconStore};
    use locus_kit::source_mutation::{SourceMutationObserver, SourceMutationSession};
    use persistence_kit::error::{StorageError, StorageResult};
    use persistence_kit::{RowStore, StorageRow};
    use std::sync::Mutex;
    /// Folds the transaction's captures at finish, checks they are visible in
    /// the source transaction, then fails it.
    struct FailingSession { lexicon: Arc<WingLexiconStore>, wing_id: String, changes: Mutex<Vec<WingLexiconChange>> }
    impl SourceMutationSession for FailingSession {
        fn observe(&self, _before: Option<&StorageRow>, after: Option<&StorageRow>, _rows: &Arc<dyn RowStore>, _now: i64) -> StorageResult<()> {
            let after = after.expect("source insert");
            let Some(TypedValue::Text(id)) = after.get("id") else { panic!("source ID"); };
            let Some(TypedValue::Text(content)) = after.get("content") else { panic!("source content"); };
            self.changes.lock().unwrap().push(WingLexiconChange { source_id: id.clone(), previous: None,
                current: Some(WingLexiconDocument { id: id.clone(), revision: 1,
                    digest: corpus_kit::content::content_digest(content), text: content.clone(),
                    raw_state: 0, raw_sensitivity: 0 }) });
            Ok(())
        }
        fn finish(&self, rows: &Arc<dyn RowStore>, now: i64) -> StorageResult<()> {
            self.lexicon.fold_mutations(&self.wing_id, &self.changes.lock().unwrap(), now / 1000, rows)
                .map_err(|error| StorageError::BackendError { underlying: error.to_string() })?;
            assert_eq!(rows.count("drawers", None)?, 1);
            assert_eq!(rows.count("corpus_provider_count_references", None)?, 1);
            Err(StorageError::BackendError { underlying: "injected after PPMI fold".into() })
        }
    }
    struct FailingObserver { lexicon: Arc<WingLexiconStore>, wing_id: String }
    impl SourceMutationObserver for FailingObserver {
        fn session(&self) -> Arc<dyn SourceMutationSession> {
            Arc::new(FailingSession { lexicon: self.lexicon.clone(), wing_id: self.wing_id.clone(), changes: Mutex::new(Vec::new()) })
        }
    }
    let now = 1_790_000_100_000;
    let mut coordinator = EstateCoordinator::new();
    let shared = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory)));
    let estate: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_storage(shared.clone(), now, None).unwrap());
    let handle = coordinator.open(estate.clone(), OwnerCredentials::new("source-rollback-test"), 0, 100).unwrap();
    let backing: Arc<dyn Storage> = shared;
    let corpus = attached_corpus(&coordinator, &handle, vec![EmbeddingModelConfig::Deterministic]);
    backing.migrate(&WingLexiconStore::payload_schema_declaration()).unwrap();
    register_attached(&mut coordinator, &handle, corpus);
    let lexicon = Arc::new(WingLexiconStore::new(backing.clone()));
    assert!(estate.set_source_mutation_observer(Some(Arc::new(FailingObserver { lexicon, wing_id: Uuid::new_v4().to_string() }))));
    let mut frame = CaptureFrame::new("alpha beta gamma", CaptureChannel::Typed, "notes",
        LatticeAnchor::udc("100"), "source-rollback-test", "deterministic");
    frame.wing = Some("First".into());
    assert!(coordinator.capture(&handle, frame, now).is_err());
    assert_eq!(backing.row_store().count("drawers", None).unwrap(), 0);
    assert_eq!(backing.row_store().count("corpus_provider_count_references", None).unwrap(), 0);
    assert_eq!(backing.row_store().count("corpus_provider_counts", None).unwrap(), 0);
}

/// The wing-lexicon settle loop over one wing with four admitted drawers: the
/// single batch rebuilds the wing, and the debt it reports afterwards is 0, so
/// the loop stops after one paid batch. The rebuild writes CorpusKit tables,
/// outside the audit log the duty census watches, so the batch itself marks
/// the census. Twin of Swift `remainingDebtDropsAfterRebuild`.
#[test]
fn wing_lexicon_settle_remaining_debt_drops_after_rebuild() {
    use genius_locus_kit::brain::duty_queue::DutyKind;
    let now = 1_790_000_100_000;
    let mut coordinator = EstateCoordinator::new();
    let shared = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory)));
    let estate: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_storage(shared.clone(), now, None).unwrap());
    let handle = coordinator.open(estate, OwnerCredentials::new("lexicon-settle-test"), 0, 100).unwrap();
    let backing: Arc<dyn Storage> = shared;
    let corpus = attached_corpus(&coordinator, &handle, vec![EmbeddingModelConfig::Deterministic]);
    backing.migrate(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration()).unwrap();
    register_attached(&mut coordinator, &handle, Arc::clone(&corpus));
    for text in ["the api timeout is thirty seconds", "the api retries twice on timeout",
                 "grocery list apples and oranges", "the retry policy waits one second"] {
        let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, "lexicon-settle-tests",
            LatticeAnchor::udc("000"), "lexicon-settle-tests", "deterministic");
        frame.wing = Some("First".into());
        let drawer = coordinator.capture(&handle, frame, now).unwrap();
        // A regular capture only queues the corpus index; index each now so
        // the corpus has settled. The attached cohort builds its records from
        // the drawer rows, not from the index.
        assert!(corpus.index_content(&drawer.id, now).unwrap(), "captured drawer {} must index", drawer.id);
    }
    assert_eq!(coordinator.duty_debt_at(&handle, DutyKind::WingLexicon, now).unwrap(), 1,
        "one wing with four admitted drawers is owed a lexicon");
    let mut seen = Vec::new();
    let paid = coordinator.pay_duty_until_settled_with(&handle, DutyKind::WingLexicon, now, |report| {
        seen.push((report.units_paid, report.remaining_debt));
    }).unwrap().units_paid;
    assert_eq!(paid, 1, "one wing is rebuilt once; got {seen:?}");
    assert_eq!(seen.len(), 1, "one paid batch settles the wing; got {seen:?}");
    assert_eq!(seen.last().map(|s| s.1), Some(0), "after the rebuild nothing is owed; got {seen:?}");
    assert_eq!(coordinator.duty_debt_at(&handle, DutyKind::WingLexicon, now).unwrap(), 0);
}

/// The derived-signal lanes read the duty queue's census
/// (brain/duty_census.rs): on a fresh handle the estate owes a wing lexicon,
/// yet the status reports `census pending` and 0, so the status read did not
/// load the wing cohort (a count would have said 1); after the duty queue's
/// census the status carries that count with its age. Twin of Swift
/// `statusReadsTheCensus`.
#[test]
fn derived_signal_lanes_read_the_duty_census() {
    use genius_locus_kit::brain::duty_queue::DutyKind;
    use genius_locus_kit::DrainStatus;
    let now = 1_790_000_100_000;
    let mut coordinator = EstateCoordinator::new();
    let shared = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory)));
    let estate: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_storage(shared.clone(), now, None).unwrap());
    let handle = coordinator.open(estate, OwnerCredentials::new("census-lane-test"), 0, 100).unwrap();
    let backing: Arc<dyn Storage> = shared;
    let corpus = attached_corpus(&coordinator, &handle, vec![EmbeddingModelConfig::Deterministic]);
    backing.migrate(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration()).unwrap();
    register_attached(&mut coordinator, &handle, Arc::clone(&corpus));
    for text in ["the api timeout is thirty seconds", "the api retries twice on timeout",
                 "grocery list apples and oranges", "the retry policy waits one second"] {
        let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, "census-lane-tests",
            LatticeAnchor::udc("000"), "census-lane-tests", "deterministic");
        frame.wing = Some("First".into());
        let drawer = coordinator.capture(&handle, frame, now).unwrap();
        assert!(corpus.index_content(&drawer.id, now).unwrap(), "captured drawer {} must index", drawer.id);
    }
    let lanes = [
        (DrainStatus::WING_LEXICON_NAME, DutyKind::WingLexicon),
        (DrainStatus::ROOM_TOPICS_NAME, DutyKind::RoomTopics),
        (DrainStatus::LATTICE_SCORE_NAME, DutyKind::LatticeScore),
    ];

    let fresh = coordinator.drain_statuses_at(&handle, now).unwrap();
    for (name, _) in lanes {
        let lane = fresh.iter().find(|d| d.name == name).unwrap_or_else(|| panic!("{name} lane"));
        assert_eq!(lane.pending, 0, "{name} reads 0 before any census");
        let detail = lane.detail.as_deref().unwrap_or("");
        assert!(detail.ends_with(", census pending"), "{name}: {detail}");
    }

    let mut counted = std::collections::HashMap::new();
    for (name, kind) in lanes {
        counted.insert(name, coordinator.duty_debt_at(&handle, kind, now).unwrap());
    }
    assert_eq!(counted[DrainStatus::WING_LEXICON_NAME], 1, "one wing with four admitted drawers is owed a lexicon");

    let after = coordinator.drain_statuses_at(&handle, now).unwrap();
    for (name, _) in lanes {
        let lane = after.iter().find(|d| d.name == name).unwrap_or_else(|| panic!("{name} lane"));
        assert_eq!(lane.pending, counted[name], "{name} carries the census count");
        let detail = lane.detail.as_deref().unwrap_or("");
        assert!(detail.starts_with("signal: "), "{name}: {detail}");
        let age = detail.rsplit_once(", census ").map(|(_, tail)| tail).unwrap_or("");
        let seconds = age.strip_suffix("s ago").unwrap_or("x");
        assert!(!seconds.is_empty() && seconds.bytes().all(|b| b.is_ascii_digit()), "{name}: {detail}");
    }
    assert!(DrainStatus::encode_settled(&after), "the derived-signal lanes never gate the encode barrier");
}
