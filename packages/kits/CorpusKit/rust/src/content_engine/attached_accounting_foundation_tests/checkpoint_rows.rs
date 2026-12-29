// checkpoint_rows.rs: checkpoint rows: the estate row, model rows, and their put and reset.

use crate::engine::ingest_accounting_schema::{
    encode_bindings, encode_snapshot, CorpusAccountingVersionBinding,
};
use persistence_kit::{Storage, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;
use super::accounting_values::{
    blob, empty_bindings, estate_snapshot_frame, int, snapshot, text, token,
};
use super::test_constants::{CHECKPOINTS, NOW_MILLIS};

/// One checkpoint row with every column present. `stored` is the stored CIAT blob.
#[allow(clippy::too_many_arguments)]
pub(super) fn checkpoint_values(
    scope: &str,
    resource: &str,
    state: &str,
    bootstrap: i64,
    epoch: i64,
    revision: i64,
    last_sequence: i64,
    model_versions: Vec<u8>,
    stored: Vec<u8>,
) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("scope_kind".to_string(), text(scope)),
        ("resource_id".to_string(), text(resource)),
        ("bootstrap_version".to_string(), int(bootstrap)),
        ("accounting_epoch".to_string(), int(epoch)),
        ("revision".to_string(), int(revision)),
        ("last_admission_sequence".to_string(), int(last_sequence)),
        ("maintenance_state".to_string(), text(state)),
        ("model_versions".to_string(), blob(&model_versions)),
        ("snapshot".to_string(), blob(&stored)),
        ("updated_at".to_string(), TypedValue::Timestamp(NOW_MILLIS)),
    ])
}

/// The estate row: bindings empty. Unbootstrapped rows carry the zero-length snapshot;
/// every established row carries a valid CIAT frame at its own epoch and revision.
pub(super) fn estate_values(
    state: &str,
    bootstrap: i64,
    epoch: i64,
    revision: i64,
) -> BTreeMap<String, TypedValue> {
    let stored = if state == "unbootstrapped" {
        Vec::new()
    } else {
        estate_snapshot_frame(epoch, revision)
    };
    checkpoint_values(
        "estate",
        "",
        state,
        bootstrap,
        epoch,
        revision,
        0,
        empty_bindings(),
        stored,
    )
}

/// A model row: its bindings in `model_versions`. Unbootstrapped rows carry the
/// zero-length snapshot; established rows carry a valid CIAT frame of their own token.
pub(super) fn model_values(
    model_id: &str,
    state: &str,
    bootstrap: i64,
    epoch: i64,
    revision: i64,
    bindings: &[CorpusAccountingVersionBinding],
) -> BTreeMap<String, TypedValue> {
    let stored = if state == "unbootstrapped" {
        Vec::new()
    } else {
        encode_snapshot(&snapshot(vec![token(
            model_id,
            epoch,
            revision,
            bindings.to_vec(),
        )]))
        .expect("valid model snapshot fixture")
    };
    checkpoint_values(
        "model",
        model_id,
        state,
        bootstrap,
        epoch,
        revision,
        0,
        encode_bindings(bindings).expect("valid model bindings fixture"),
        stored,
    )
}

pub(super) fn put_checkpoint(storage: &Arc<dyn Storage>, values: BTreeMap<String, TypedValue>) {
    storage
        .row_store()
        .insert(CHECKPOINTS, values)
        .expect("insert checkpoint row");
}

pub(super) fn reset_checkpoints(storage: &Arc<dyn Storage>) {
    storage
        .row_store()
        .delete(CHECKPOINTS, &StoragePredicate::IsTrue)
        .expect("clear checkpoints");
}
