// work_rows.rs: work and model-work rows.

use persistence_kit::{Storage, StorageRow, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;
use substrate_types::HLC;
use super::accounting_values::{blob, int, text, with_edits};
use super::test_constants::{CHUNK_ID, MODEL_VERSION, NOW_MILLIS, SPLIT_MODEL, WORK};

fn work_values() -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("chunk_id".to_string(), text(CHUNK_ID)),
        ("source_id".to_string(), text("drawer-1")),
        (
            "stamp".to_string(),
            blob(&HLC::new(NOW_MILLIS, 0, 7).wire_bytes()),
        ),
        (
            "original_write_instant".to_string(),
            TypedValue::Timestamp(NOW_MILLIS),
        ),
        ("admission_epoch".to_string(), int(1)),
        ("admission_sequence".to_string(), int(5)),
        ("requirements_bitmap".to_string(), int(0b01)),
        ("keyword_epoch".to_string(), int(0)),
        ("keyword_admission_sequence".to_string(), int(0)),
        ("lifecycle_bitmap".to_string(), int(0b01)),
    ])
}

pub(super) fn put_work(storage: &Arc<dyn Storage>) {
    storage
        .row_store()
        .insert(WORK, work_values())
        .expect("insert work row");
}

fn model_row_values() -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("chunk_id".to_string(), text(CHUNK_ID)),
        ("model_id".to_string(), text(SPLIT_MODEL)),
        ("model_version".to_string(), text(MODEL_VERSION)),
        ("accounting_epoch".to_string(), int(1)),
        ("admission_sequence".to_string(), int(5)),
        ("requirements_bitmap".to_string(), int(0b01)),
        ("representation_bitmap".to_string(), int(0b01)),
        ("basis_generation".to_string(), int(0)),
        ("basis_digest".to_string(), TypedValue::Null),
        ("codec_identity".to_string(), blob(&[1, 2])),
        ("derived_bitmap".to_string(), int(0)),
        ("derived_admission_sequence".to_string(), int(0)),
        ("payment_bitmap".to_string(), int(0)),
        ("paid_admission_sequence".to_string(), int(0)),
        ("payment_revision".to_string(), int(0)),
    ])
}

pub(super) fn work_row(edits: &[(&str, TypedValue)]) -> StorageRow {
    StorageRow::new(with_edits(work_values(), edits))
}

pub(super) fn model_row(edits: &[(&str, TypedValue)]) -> StorageRow {
    StorageRow::new(with_edits(model_row_values(), edits))
}
