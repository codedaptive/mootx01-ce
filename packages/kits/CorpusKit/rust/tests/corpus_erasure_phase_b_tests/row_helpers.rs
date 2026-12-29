// Row and identity helpers, and reads of the shared identity vectors.
use super::*;

// ── Row and identity helpers ────────────────────────────────────────────────

pub(crate) fn row_id(row: &Row) -> Uuid {
    match row.get("id") {
        Some(TypedValue::Uuid(id)) => *id,
        Some(TypedValue::Text(text)) => Uuid::parse_str(text).expect("id parses as a UUID"),
        other => panic!("id is not a UUID: {other:?}"),
    }
}

pub(crate) fn row_text(row: &Row) -> String {
    match row.get("text") {
        Some(TypedValue::Text(text)) => text.clone(),
        other => panic!("text is not Text: {other:?}"),
    }
}

/// The full-width stamp of a chunk or erasure row.
pub(crate) fn stamp_of(row: &Row) -> HLC {
    let int = |column: &str| match row.get(column) {
        Some(TypedValue::Int(v)) => *v,
        other => panic!("{column} is not an Int: {other:?}"),
    };
    HLC {
        physical_time: int("physical_time"),
        logical_count: i32::try_from(int("logical_count")).expect("logical_count fits i32"),
        node_id: i32::try_from(int("node_id")).expect("node_id fits i32"),
    }
}

/// The erasure row values a peer sends for `source_id` under `key` at `stamp`.
pub(crate) fn erasure_values(key: Uuid, source_id: &str, stamp: HLC) -> Row {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(key)),
        ("source_id".to_string(), TypedValue::Text(source_id.into())),
        ("physical_time".to_string(), TypedValue::Int(stamp.physical_time)),
        ("logical_count".to_string(), TypedValue::Int(i64::from(stamp.logical_count))),
        ("node_id".to_string(), TypedValue::Int(i64::from(stamp.node_id))),
    ])
}

/// The erasure rows of `source_id` produced by a fresh device that expunges it at `at`. The
/// rows stand in for a peer's erasure, as they would arrive over sync.
pub(crate) fn expunged_elsewhere(tag: &str, source_id: &str, at: i64) -> Vec<Row> {
    let elsewhere = Device::open(tag);
    elsewhere.corpus.expunge(source_id, at).expect("expunge on the other device");
    elsewhere.erasure_rows(source_id)
}

/// The chunk id S-249 derives for `text` ingested into `source_id` (offset 0) while the source's
/// folded frontier is `frontier`: UUIDv5 over the chunk namespace, with the name
/// `source US 0 US text US erasure:physical.logical.node`.
pub(crate) fn frontier_chunk_id(source_id: &str, text: &str, frontier: HLC) -> Uuid {
    let frontier_field = format!("erasure:{}.{}.{}", frontier.physical_time, frontier.logical_count, frontier.node_id);
    let name = [source_id, "0", text, frontier_field.as_str()].join("\u{1f}");
    let namespace = Uuid::parse_str(CHUNK_NAMESPACE).expect("chunk namespace");
    Uuid::new_v5(&namespace, name.as_bytes())
}

/// The chunk id of `text` ingested into `source_id` before any erasure (the three-field name).
pub(crate) fn plain_chunk_id(source_id: &str, text: &str) -> Uuid {
    let name = [source_id, "0", text].join("\u{1f}");
    let namespace = Uuid::parse_str(CHUNK_NAMESPACE).expect("chunk namespace");
    Uuid::new_v5(&namespace, name.as_bytes())
}

/// The shared identity fixture, read and parsed. The Swift writer owns the file; the Rust tests
/// only read it. Its expected values are pinned literals, so no port recomputes them here.
pub(crate) fn identity_fixture() -> serde_json::Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/SharedVectors/corpus_erasure_identity_vectors.json");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read the shared identity fixture {path}: {e}"));
    serde_json::from_str(&text).expect("the fixture is JSON")
}

/// The named vector of one group (`erasure_vectors` or `chunk_vectors`).
pub(crate) fn fixture_vector<'a>(fixture: &'a serde_json::Value, group: &str, name: &str) -> &'a serde_json::Value {
    fixture[group]
        .as_array()
        .expect("a vector group is an array")
        .iter()
        .find(|vector| vector["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("no vector {name} in {group}"))
}

pub(crate) fn vector_int(vector: &serde_json::Value, field: &str) -> i64 {
    vector[field].as_i64().unwrap_or_else(|| panic!("{field} is an integer"))
}

pub(crate) fn vector_str<'a>(vector: &'a serde_json::Value, field: &str) -> &'a str {
    vector[field].as_str().unwrap_or_else(|| panic!("{field} is a string"))
}

/// The stamp of an erasure vector (`physical_time`, `logical_count`, `node_id`).
pub(crate) fn vector_stamp(vector: &serde_json::Value) -> HLC {
    HLC {
        physical_time: vector_int(vector, "physical_time"),
        logical_count: i32::try_from(vector_int(vector, "logical_count")).expect("logical_count fits i32"),
        node_id: i32::try_from(vector_int(vector, "node_id")).expect("node_id fits i32"),
    }
}

pub(crate) fn vector_uuid(vector: &serde_json::Value) -> Uuid {
    Uuid::parse_str(vector_str(vector, "expected_uuid")).expect("expected_uuid parses as a UUID")
}
