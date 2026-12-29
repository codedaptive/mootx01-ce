// Seeding through the owner and the base storage.
use super::*;

// ─── Seeding through the owner and the base storage ──────────────────────────

pub(crate) fn text(value: &str) -> TypedValue {
    TypedValue::Text(value.to_string())
}

/// Upserts one row through the base storage, bypassing the probe, so seeding is not logged.
pub(crate) fn upsert_row(est: &Estate, table: &str, pairs: Vec<(&str, TypedValue)>, conflict: &[&str]) {
    let values: BTreeMap<String, TypedValue> = pairs
        .into_iter()
        .map(|(column, value)| (column.to_string(), value))
        .collect();
    let conflict: Vec<String> = conflict.iter().map(|column| column.to_string()).collect();
    est.base
        .row_store()
        .upsert(table, values, &conflict)
        .expect("seed a row through the base storage");
}

pub(crate) fn counts_row(model_id: &str, model_version: &str, counts: Vec<u8>) -> PersistedCounts {
    PersistedCounts {
        model_id: model_id.to_string(),
        model_version: model_version.to_string(),
        counts,
        document_count: 1,
        vocab_size: 1,
        updated_at_millis: NOW_MILLIS,
    }
}

/// Writes a counts row through the owner. A second write to one key replaces it.
pub(crate) fn seed_counts(est: &Estate, model_id: &str, model_version: &str, counts: Vec<u8>) {
    est.store
        .upsert(&counts_row(model_id, model_version, counts))
        .expect("seed a counts row through the owner");
}

/// Writes a decodable reference row through the owner.
pub(crate) fn seed_reference(est: &Estate, model_id: &str, model_version: &str, content_id: &str) {
    let row = PersistedCountsReference {
        model_id: model_id.to_string(),
        model_version: model_version.to_string(),
        content_id: content_id.to_string(),
        revision: 1,
        digest: format!("digest-{content_id}"),
        updated_at_millis: NOW_MILLIS,
        flags: 0,
        growth_term_digests: Vec::new(),
    };
    est.store
        .upsert_reference_into(&row, &est.base.row_store())
        .expect("seed a reference row through the owner");
}

/// Writes a basis row for the exact key. The basis table is reported, never changed.
pub(crate) fn seed_basis_row(est: &Estate, model_id: &str, model_version: &str) {
    upsert_row(
        est,
        BASIS,
        vec![
            ("model_id", text(model_id)),
            ("model_version", text(model_version)),
            ("part_index", TypedValue::Int(0)),
            ("basis", TypedValue::Blob(vec![1, 2, 3])),
            ("trained_at", TypedValue::Timestamp(NOW_MILLIS)),
            ("trained_chunk_count", TypedValue::Int(1)),
            ("ext", TypedValue::Null),
        ],
        &["model_id", "model_version", "part_index"],
    );
}
