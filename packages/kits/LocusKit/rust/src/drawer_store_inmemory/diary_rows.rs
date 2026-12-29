//! Diary row encoding and decoding.
use super::*;

pub(super) fn diary_values(e: &DiaryEntry) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".to_string(), TypedValue::Text(e.id.clone()));
    m.insert(
        "agentName".to_string(),
        TypedValue::Text(e.agent_name.clone()),
    );
    m.insert("entry".to_string(), TypedValue::Text(e.entry.clone()));
    m.insert("topic".to_string(), TypedValue::Text(e.topic.clone()));
    m.insert("wing".to_string(), TypedValue::Text(e.wing.clone()));
    m.insert("room".to_string(), TypedValue::Text(e.room.clone()));
    m.insert("filedAt".to_string(), TypedValue::Timestamp(e.filed_at));
    m.insert(
        "embeddingModelID".to_string(),
        TypedValue::Text(e.embedding_model_id.clone()),
    );
    m.insert(
        "tombstonedAt".to_string(),
        e.tombstoned_at
            .map(TypedValue::Timestamp)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "removedByBatch".to_string(),
        e.removed_by_batch
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "operationalBitmap".to_string(),
        TypedValue::Bitmap(e.operational_bitmap),
    );
    // Explicit reward channel (NEURONKIT_SPEC § 9 C-15).
    // REAL nullable: bind f64 or Null.
    m.insert(
        "reward".to_string(),
        e.reward.map(TypedValue::Float).unwrap_or(TypedValue::Null),
    );
    m.insert(
        "rewardProvenance".to_string(),
        e.reward_provenance
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m
}

pub(super) fn diary_from_row(row: &StorageRow) -> DiaryEntry {
    DiaryEntry {
        id: string_value_of(row.get("id")),
        agent_name: string_value_of(row.get("agentName")),
        entry: string_value_of(row.get("entry")),
        topic: string_value_of(row.get("topic")),
        wing: string_value_of(row.get("wing")),
        room: string_value_of(row.get("room")),
        filed_at: i64_value_of(row.get("filedAt")),
        embedding_model_id: string_value_of(row.get("embeddingModelID")),
        tombstoned_at: opt_int_value_of(row.get("tombstonedAt")),
        removed_by_batch: opt_string_value_of(row.get("removedByBatch")),
        operational_bitmap: i64_value_of(row.get("operationalBitmap")),
        // Explicit reward channel (NEURONKIT_SPEC § 9 C-15).
        // SQLite returns Float or Null; opt_float_value_of handles both.
        reward: opt_float_value_of(row.get("reward")),
        reward_provenance: opt_string_value_of(row.get("rewardProvenance")),
    }
}
