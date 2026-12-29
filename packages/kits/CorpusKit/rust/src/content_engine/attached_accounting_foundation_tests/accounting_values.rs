// accounting_values.rs: typed values, bindings, resource tokens and snapshots for accounting rows.

use crate::engine::ingest_accounting_schema::{
    encode_bindings, encode_snapshot, CorpusAccountingResourceToken, CorpusAccountingSnapshot,
    CorpusAccountingVersionBinding,
};
use persistence_kit::TypedValue;
use std::collections::BTreeMap;

pub(super) fn int(value: i64) -> TypedValue {
    TypedValue::Int(value)
}

pub(super) fn text(value: &str) -> TypedValue {
    TypedValue::Text(value.to_string())
}

pub(super) fn blob(value: &[u8]) -> TypedValue {
    TypedValue::Blob(value.to_vec())
}

pub(super) fn with_edits(
    mut values: BTreeMap<String, TypedValue>,
    edits: &[(&str, TypedValue)],
) -> BTreeMap<String, TypedValue> {
    for (key, value) in edits {
        values.insert((*key).to_string(), value.clone());
    }
    values
}

pub(super) fn binding(model_version: &str, codec: &[u8]) -> CorpusAccountingVersionBinding {
    CorpusAccountingVersionBinding {
        model_version: model_version.to_string(),
        codec_identity: codec.to_vec(),
    }
}

pub(super) fn token(
    model_id: &str,
    accounting_epoch: i64,
    revision: i64,
    model_versions: Vec<CorpusAccountingVersionBinding>,
) -> CorpusAccountingResourceToken {
    CorpusAccountingResourceToken {
        model_id: model_id.to_string(),
        accounting_epoch,
        revision,
        model_versions,
    }
}

pub(super) fn snapshot(resources: Vec<CorpusAccountingResourceToken>) -> CorpusAccountingSnapshot {
    CorpusAccountingSnapshot {
        estate_epoch: 1,
        estate_revision: 2,
        resources,
    }
}

pub(super) fn empty_bindings() -> Vec<u8> {
    encode_bindings(&[]).expect("valid empty bindings fixture")
}

pub(super) fn estate_snapshot_frame(epoch: i64, revision: i64) -> Vec<u8> {
    encode_snapshot(&CorpusAccountingSnapshot {
        estate_epoch: epoch,
        estate_revision: revision,
        resources: Vec::new(),
    })
    .expect("valid estate snapshot fixture")
}
