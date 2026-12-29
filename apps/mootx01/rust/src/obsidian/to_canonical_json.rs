//! `to_canonical_json`: an `ObsidianStatus` as sorted-key JSON, with
//! `insert_checkpoint`, the helper only it uses.

use std::collections::BTreeMap;

use super::ObsidianStatus;

/// Serialize an ObsidianStatus to a canonical sorted-key JSON Value.
///
/// Keys are sorted alphabetically via BTreeMap, matching the vector files'
/// field order after normalize_json.
///
/// The _comment field is NEVER included in output. Only the wire fields
/// defined in the contract appear.
pub fn to_canonical_json(status: &ObsidianStatus) -> serde_json::Value {
    let mut btree: BTreeMap<&str, serde_json::Value> = BTreeMap::new();

    match status {
        ObsidianStatus::Starting => {
            btree.insert("state", serde_json::Value::String("starting".to_string()));
        }

        ObsidianStatus::Scanning => {
            btree.insert("state", serde_json::Value::String("scanning".to_string()));
        }

        ObsidianStatus::Synchronizing { pending_count, total_count, checkpoint_at, record_count } => {
            btree.insert("state", serde_json::Value::String("synchronizing".to_string()));
            // pendingCount and totalCount appear together — both or neither.
            if let (Some(p), Some(t)) = (pending_count, total_count) {
                btree.insert("pendingCount", serde_json::Value::Number((*p).into()));
                btree.insert("totalCount", serde_json::Value::Number((*t).into()));
            }
            // Common checkpoint fields — both or neither.
            insert_checkpoint(&mut btree, checkpoint_at.as_deref(), *record_count);
        }

        ObsidianStatus::Idle { checkpoint_at, record_count } => {
            btree.insert("state", serde_json::Value::String("idle".to_string()));
            insert_checkpoint(&mut btree, checkpoint_at.as_deref(), *record_count);
        }

        ObsidianStatus::Waiting { until, checkpoint_at, record_count } => {
            btree.insert("state", serde_json::Value::String("waiting".to_string()));
            if let Some(u) = until {
                btree.insert("until", serde_json::Value::String(u.clone()));
            }
            insert_checkpoint(&mut btree, checkpoint_at.as_deref(), *record_count);
        }

        ObsidianStatus::Paused { checkpoint_at, record_count } => {
            btree.insert("state", serde_json::Value::String("paused".to_string()));
            insert_checkpoint(&mut btree, checkpoint_at.as_deref(), *record_count);
        }

        ObsidianStatus::Interrupted { reason, retryable, pending_count, total_count, checkpoint_at, record_count } => {
            btree.insert("state", serde_json::Value::String("interrupted".to_string()));
            btree.insert("reason", serde_json::Value::String(reason.clone()));
            btree.insert("retryable", serde_json::Value::Bool(*retryable));
            // pendingCount/totalCount appear together when interrupted mid-batch.
            if let (Some(p), Some(t)) = (pending_count, total_count) {
                btree.insert("pendingCount", serde_json::Value::Number((*p).into()));
                btree.insert("totalCount", serde_json::Value::Number((*t).into()));
            }
            insert_checkpoint(&mut btree, checkpoint_at.as_deref(), *record_count);
        }

        ObsidianStatus::Blocked { reason, checkpoint_at, record_count } => {
            btree.insert("state", serde_json::Value::String("blocked".to_string()));
            btree.insert("reason", serde_json::Value::String(reason.clone()));
            insert_checkpoint(&mut btree, checkpoint_at.as_deref(), *record_count);
        }

        ObsidianStatus::Failed { reason, retryable, checkpoint_at, record_count } => {
            btree.insert("state", serde_json::Value::String("failed".to_string()));
            btree.insert("reason", serde_json::Value::String(reason.clone()));
            btree.insert("retryable", serde_json::Value::Bool(*retryable));
            insert_checkpoint(&mut btree, checkpoint_at.as_deref(), *record_count);
        }
    }

    // Convert sorted BTreeMap into a serde_json::Map to produce sorted-key JSON.
    let mut map = serde_json::Map::new();
    for (k, v) in btree {
        map.insert(k.to_string(), v);
    }
    serde_json::Value::Object(map)
}

/// Insert checkpointAt and recordCount together — both or neither.
///
/// Enforces the contract invariant at the serialization boundary:
/// if one is Some, the other must also be Some; mismatched pairs are silently
/// omitted (both fields absent) rather than producing a malformed output.
fn insert_checkpoint(
    btree: &mut BTreeMap<&str, serde_json::Value>,
    checkpoint_at: Option<&str>,
    record_count: Option<i64>,
) {
    // Both present or both absent — invariant enforced here.
    if let (Some(ca), Some(rc)) = (checkpoint_at, record_count) {
        btree.insert("checkpointAt", serde_json::Value::String(ca.to_string()));
        btree.insert("recordCount", serde_json::Value::Number(rc.into()));
    }
    // If mismatched, omit both (fail safely).
}

#[cfg(test)]
#[path = "to_canonical_json_tests.rs"]
mod tests;
