//! Drawer row encoding.
use super::*;

/// Encodes a `Drawer` for insert, including the pre-computed
/// `content_fingerprint` column (32-byte `Fingerprint256::wire_bytes()`).
/// `fingerprint` is a required parameter (not computed here) because this
/// is a free function with no `estate_uuid` in scope; callers compute it
/// via `EstateFingerprintFamilies::new(...).fingerprint(d)` before calling.
/// Required, not `Option`, so a new insert call site cannot forget to
/// populate the column.
pub(super) fn drawer_values(d: &Drawer, fingerprint: &Fingerprint256) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".to_string(), TypedValue::Text(d.id.clone()));
    m.insert("content".to_string(), TypedValue::Text(d.content.clone()));
    m.insert(
        "parent_node_id".to_string(),
        TypedValue::Text(d.parent_node_id.clone()),
    );
    m.insert(
        "sourceFile".to_string(),
        d.source_file
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "chunkIndex".to_string(),
        d.chunk_index
            .map(TypedValue::Int)
            .unwrap_or(TypedValue::Null),
    );
    m.insert("addedBy".to_string(), TypedValue::Text(d.added_by.clone()));
    m.insert("filedAt".to_string(), TypedValue::Timestamp(d.filed_at));
    // event_time is always non-optional; always persist the resolved value.
    // The SQLite column is NOT NULL since v23 (schema/drawers_table.rs); the v22 → v23 hop is
    // the only repair of NULL rows.
    m.insert(
        "eventTime".to_string(),
        TypedValue::Timestamp(d.event_time),
    );
    m.insert(
        "embeddingModelID".to_string(),
        TypedValue::Text(d.embedding_model_id.clone()),
    );
    m.insert(
        "tombstonedAt".to_string(),
        d.tombstoned_at
            .map(TypedValue::Timestamp)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "removedByBatch".to_string(),
        d.removed_by_batch
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert("provenance".to_string(), TypedValue::Bitmap(d.provenance));
    m.insert(
        "adjectiveBitmap".to_string(),
        TypedValue::Bitmap(d.adjective_bitmap),
    );
    // Use the drawer struct's operational_bitmap directly: every bit is
    // managed by the write path that owns it before drawer_values runs.
    m.insert(
        "operationalBitmap".to_string(),
        TypedValue::Bitmap(d.operational_bitmap),
    );
    m.insert(
        "lineageID".to_string(),
        TypedValue::Text(d.lineage_id.to_string()),
    );
    m.insert("udcCode".to_string(), TypedValue::Text(d.udc_code.clone()));
    m.insert(
        "udcFacets".to_string(),
        d.udc_facets
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "wikidataQID".to_string(),
        d.wikidata_qid
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "wikidataQidsSecondary".to_string(),
        d.wikidata_qids_secondary
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "content_fingerprint".to_string(),
        TypedValue::Blob(fingerprint.wire_bytes().to_vec()),
    );
    // SSC facts: a fresh capture may carry them when the caller already ran
    // the enrichment stage; otherwise None until set_ssc_facts runs after
    // the write.
    m.insert(
        "ssc_facts".to_string(),
        d.ssc_facts
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    // Subject trio: a fresh capture MAY carry a subject (the filing
    // AI provides it at file time); backfill and the model rider populate
    // the rest via set_subject_representation.
    m.insert(
        "subject".to_string(),
        d.subject
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "subject_pipeline_version".to_string(),
        d.subject_pipeline_version
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "subject_at".to_string(),
        d.subject_at
            .map(TypedValue::Timestamp)
            .unwrap_or(TypedValue::Null),
    );
    m
}
