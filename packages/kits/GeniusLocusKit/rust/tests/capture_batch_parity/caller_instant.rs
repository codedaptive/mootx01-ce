// codechi:test rit
use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{Storage, TypedValue};
use uuid::Uuid;

use super::support::{frame, open_one};

/// The caller's write instant, in epoch milliseconds (2024-03-05T06:07:08.123Z).
const CALLER_NOW: i64 = 1_709_618_828_123;
/// An import record's own capture date, in epoch milliseconds (2022-07-01T00:00:00Z).
const IMPORT_CAPTURE_DATE: i64 = 1_656_633_600_000;

/// Every batch drawer is filed at the caller's `now`, returned and persisted;
/// a frame carrying its own `capture_date` keeps that date instead.
#[test]
fn capture_batch_stamps_caller_instant() {
    let (mut coord, handle) = open_one();
    let mut dated = frame("imported drawer with its own capture date");
    dated.capture_date = Some(IMPORT_CAPTURE_DATE);
    let drawers = coord
        .capture_batch(
            &handle,
            vec![frame("first stamped drawer"), frame("second stamped drawer"), dated],
            CALLER_NOW,
        )
        .expect("batch capture");
    assert_eq!(drawers.len(), 3);
    let estate = coord.estate_for(&handle).expect("estate");
    for drawer in &drawers[..2] {
        assert_eq!(drawer.filed_at, CALLER_NOW, "returned filed_at must be the caller's now");
        let stored = estate.get_drawer(&drawer.id).expect("read").expect("persisted");
        assert_eq!(stored.filed_at, CALLER_NOW, "persisted filed_at must be the caller's now");
    }
    assert_eq!(drawers[2].filed_at, IMPORT_CAPTURE_DATE, "returned filed_at must keep capture_date");
    let stored = estate.get_drawer(&drawers[2].id).expect("read").expect("persisted");
    assert_eq!(stored.filed_at, IMPORT_CAPTURE_DATE, "persisted filed_at must keep capture_date");
}

/// The batch's wing-lexicon fold runs at the operation's `now`, not at a
/// frame's `capture_date`. The attached corpus sits on its own backing (the
/// shape `provision` builds from an `EstateBackingStorage`), so no
/// source-mutation observer is installed and `fold_wing_lexicon_mutation`
/// writes the dirty marker; its `updated_at` is the instant the fold saw.
#[test]
fn capture_batch_folds_wing_lexicon_at_caller_instant() {
    use corpus_kit::{
        CorpusContentConfiguration, CorpusContentEngine, CorpusIndexUnitPolicy, CorpusOperatingMode,
        EmbeddingModelConfig,
    };
    use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;
    use genius_locus_kit::intake::LocusDrawerContentSource;
    // A whole second, so the marker's seconds-to-millis round trip is exact.
    const FOLD_NOW: i64 = 1_790_000_100_000;
    let mut coord = EstateCoordinator::new();
    let source = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(source, FOLD_NOW, None).expect("drawer store"));
    let handle = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    let corpus_backing: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let config = CorpusContentConfiguration::new(CorpusOperatingMode::Attached, CorpusIndexUnitPolicy::WholeContent)
        .expect("attached whole-content configuration");
    let source = Arc::new(LocusDrawerContentSource::new(coord.estate_for(&handle).expect("estate").clone()));
    let corpus = Arc::new(
        CorpusContentEngine::open(corpus_backing.clone(), config, source, vec![EmbeddingModelConfig::Deterministic])
            .expect("corpus"),
    );
    corpus_backing.migrate(&WingLexiconStore::payload_schema_declaration()).expect("payload schema");
    crate::attached_corpus::register_attached(&mut coord, &handle, corpus);
    assert!(!coord.estate_for(&handle).expect("estate").has_source_mutation_observer());

    let mut imported = frame("imported note alpha beta gamma");
    imported.wing = Some("First".to_string());
    imported.capture_date = Some(IMPORT_CAPTURE_DATE);
    let drawers = coord.capture_batch(&handle, vec![imported], FOLD_NOW).expect("batch capture");
    assert_eq!(drawers[0].filed_at, IMPORT_CAPTURE_DATE, "the frame files at its capture_date");

    let markers = corpus_backing
        .row_store()
        .query("corpus_provider_counts", None, &[], None, None)
        .expect("counts rows");
    assert_eq!(markers.len(), 1, "one dirty marker for the touched wing");
    assert_eq!(
        markers[0].get("updated_at"),
        Some(&TypedValue::Timestamp(FOLD_NOW)),
        "the fold marks the wing dirty at the batch's now, not the frame's capture_date"
    );
}
