//! Recall-trace row encoding and decoding.
use super::*;

pub(super) fn recall_trace_values(item: &RecallTraceItem) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".to_string(), TypedValue::Text(item.id.clone()));
    m.insert("target".to_string(), TypedValue::Text(item.target.clone()));
    // recalled_at is stored as TEXT ISO8601 per the fleet rule. The
    // RecallTraceItem already carries the ISO8601 string, so no
    // conversion happens here.
    m.insert(
        "recalledAt".to_string(),
        TypedValue::Text(item.recalled_at.clone()),
    );
    m.insert(
        "score".to_string(),
        item.score
            .map(TypedValue::Float)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "operationalBitmap".to_string(),
        TypedValue::Bitmap(item.operational_bitmap),
    );
    // Lane-attribution trio. TEXT nullable: Null
    // when the writer has no attribution (plain locus-verb traces); the
    // recall coordinator fills all three.
    m.insert(
        "door".to_string(),
        item.door
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "composition".to_string(),
        item.composition
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "laneRanks".to_string(),
        item.lane_ranks
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m
}

pub(super) fn recall_trace_from_row(row: &StorageRow) -> RecallTraceItem {
    RecallTraceItem {
        id: string_value_of(row.get("id")),
        target: string_value_of(row.get("target")),
        recalled_at: recalled_at_string(row.get("recalledAt")),
        score: opt_float_value_of(row.get("score")),
        operational_bitmap: i64_value_of(row.get("operationalBitmap")),
        door: opt_string_value_of(row.get("door")),
        composition: opt_string_value_of(row.get("composition")),
        lane_ranks: opt_string_value_of(row.get("laneRanks")),
    }
}

/// Decode an ISO8601 TEXT timestamp column (`recall_trace.recalledAt`,
/// `recall_ratings.updated_at`) to its string, tolerating both the
/// `Text` form (the InMemory backend round-trips the raw string) and the
/// `Timestamp` form (the SQLite / Postgres backends parse the TEXT column to
/// epoch milliseconds on read because the column is declared `.timestamp`,
/// then we re-render the canonical ISO8601). Without the Timestamp arm, a persisted
/// reopen would surface an empty `recalled_at`, breaking the dreaming reward
/// sweep's `recalledAt` windowing on durable backends. The InMemory backend
/// round-trips the raw string, so tests on it do not reach this arm.
/// Every other LocusKit decoder applies the same read-back tolerance to timestamp columns.
pub(super) fn recalled_at_string(v: Option<&TypedValue>) -> String {
    match v {
        Some(TypedValue::Text(s)) => s.clone(),
        Some(TypedValue::Timestamp(ms)) => format_iso8601(*ms),
        _ => String::new(),
    }
}
