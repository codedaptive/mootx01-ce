// codechi:test rit
use corpus_kit::index_state_operational::{
    basis_generation, clearing_coverage_and_generation, coverage_mask, fresh_checkpoint_bitmap,
    has_dense_text, is_fully_covered, is_lexically_indexed, is_removed, setting_coverage_slot,
    soft_removed_bitmap, INDEX_BIT_REMOVED, INDEX_BIT_SHARED_ROWS_RETAINED,
};
use corpus_kit::{CorpusIndexState, CorpusIndexStateStore};
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use std::sync::Arc;
use uuid::Uuid;

/// BITMAP_LAYOUT; twins CorpusIndexBitmapTests.isFullyCoveredTruthTable and bitmapFieldAccessorMathIsCorrect.
#[test]
fn coverage_fields_and_predicates_match_swift() {
    let mut bitmap = fresh_checkpoint_bitmap();
    for slot in [1, 2, 4] {
        bitmap = setting_coverage_slot(bitmap, slot, 7);
    }
    assert_eq!(coverage_mask(bitmap), 0x16);
    assert_eq!(basis_generation(bitmap), 7);
    assert!(is_lexically_indexed(bitmap));
    assert!(!is_removed(bitmap));
    assert!(!has_dense_text(bitmap));
    assert!(is_fully_covered(bitmap, 0x16, 7));
    assert!(is_fully_covered(bitmap, 0x02, 7));
    assert!(is_fully_covered(bitmap, 0, 7));
    assert!(!is_fully_covered(bitmap, 0x17, 7));
    assert!(!is_fully_covered(bitmap, 0x16, 8));
    assert!(!is_fully_covered(bitmap, 0, 8));
    let cleared = clearing_coverage_and_generation(bitmap);
    assert_eq!(coverage_mask(cleared), 0);
    assert_eq!(basis_generation(cleared), 0);
    assert!(is_lexically_indexed(cleared));
    assert_eq!(soft_removed_bitmap(false), INDEX_BIT_REMOVED);
    assert_eq!(soft_removed_bitmap(true), INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED);
    assert_eq!(basis_generation(setting_coverage_slot(cleared, 1, 17)), 1);
}

/// BITMAP_LAYOUT; twins CorpusIndexBitmapTests.basisGenerationCounterWrapsAt16,
/// generationBumpInvalidatesCoverageWithoutRowWrites and wraparoundSweepClearsAllCoverageBits.
#[test]
fn generation_wrap_and_sweep_preserve_lexical_state() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::nil()));
    storage.migrate(&CorpusIndexStateStore::schema_declaration()).unwrap();
    let store = CorpusIndexStateStore::new(storage);
    assert_eq!(store.basis_generation().unwrap(), 0);
    let bitmap = setting_coverage_slot(fresh_checkpoint_bitmap(), 5, 7);
    store.advance(&CorpusIndexState {
        content_id: "row".into(), revision: 1, digest: "digest".into(), index_version: 2,
        applied_cursor: None, updated_at_millis: 1_000, operational_bitmap: bitmap,
    }).unwrap();
    for generation in 1..=15 {
        assert_eq!(store.increment_basis_generation().unwrap(), generation);
        assert_eq!(store.state("row").unwrap().unwrap().operational_bitmap, bitmap);
    }
    assert_eq!(store.increment_basis_generation().unwrap(), 0);
    assert_eq!(store.state("row").unwrap().unwrap().operational_bitmap, bitmap);
    store.reset_generation_sweep().unwrap();
    assert_eq!(store.basis_generation().unwrap(), 0);
    let after = store.state("row").unwrap().unwrap().operational_bitmap;
    assert_eq!(coverage_mask(after), 0);
    assert_eq!(basis_generation(after), 0);
    assert!(is_lexically_indexed(after));
    assert!(!is_fully_covered(after, 0x20, 0));
}
