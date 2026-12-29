//! The revision hash a listing commits to: the authorization, scope, order and
//! every row, hashed over their canonical JSON.

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use super::canonical_json::canonical_json;
use super::memory_list_scope::MemoryListScope;
use super::{MemoryListAuthorization, MemoryListSnapshotRow};

const REVISION_VERSION: &str = "moot_memory_list_revision_v1";
/// The order the listing and its revision commit to: newest drawer event first,
/// in whole milliseconds; ties broken by memory_id bytes ascending. The revision
/// hashes this token, so changing the order changes every revision.
const ORDER_RULE: &str = "event_time_ms_desc_memory_id_bytes_asc";

pub(super) fn revision(
    authorization: &MemoryListAuthorization,
    authorization_generation: &str,
    scope: &MemoryListScope,
    rows: &[MemoryListSnapshotRow],
) -> String {
    let material = Value::Object(Map::from_iter([
        (
            "authorization".to_owned(),
            Value::Object(Map::from_iter([
                (
                    "authorization_generation".to_owned(),
                    Value::String(authorization_generation.to_owned()),
                ),
                (
                    "caller_binding".to_owned(),
                    Value::String(authorization.caller_binding.clone()),
                ),
                (
                    "context_id".to_owned(),
                    Value::String(authorization.context_id.clone()),
                ),
                (
                    "policy_version".to_owned(),
                    Value::String(authorization.policy_version.clone()),
                ),
            ])),
        ),
        (
            "estate_id".to_owned(),
            Value::String(scope.estate_id.hyphenated().to_string()),
        ),
        (
            "revision_version".to_owned(),
            Value::String(REVISION_VERSION.to_owned()),
        ),
        (
            "rows".to_owned(),
            Value::Array(rows.iter().map(revision_row).collect()),
        ),
        (
            "scope".to_owned(),
            Value::Object(Map::from_iter([
                (
                    "filter".to_owned(),
                    scope.filter.map_or(Value::Null, |filter| {
                        Value::String(filter.as_str().to_owned())
                    }),
                ),
                (
                    "order".to_owned(),
                    Value::String(ORDER_RULE.to_owned()),
                ),
                (
                    "room".to_owned(),
                    scope.room.clone().map_or(Value::Null, Value::String),
                ),
                ("wing".to_owned(), Value::String(scope.wing.clone())),
            ])),
        ),
        (
            "total".to_owned(),
            Value::Number((rows.len() as u64).into()),
        ),
    ]));
    let canonical = canonical_json(&material);
    format!("{:x}", Sha256::digest(canonical.as_bytes()))
}

fn revision_row(row: &MemoryListSnapshotRow) -> Value {
    Value::Object(Map::from_iter([
        (
            "ancestry_ids".to_owned(),
            Value::Array(
                row.ancestry_ids
                    .iter()
                    .map(|id| Value::String(id.hyphenated().to_string()))
                    .collect(),
            ),
        ),
        (
            "ancestry_names".to_owned(),
            Value::Array(
                row.ancestry_names
                    .iter()
                    .map(|name| Value::String(name.clone()))
                    .collect(),
            ),
        ),
        (
            "eligibility".to_owned(),
            Value::String(row.eligibility_state.clone()),
        ),
        (
            "memory_id".to_owned(),
            Value::String(row.memory_id.hyphenated().to_string()),
        ),
        (
            "projection".to_owned(),
            Value::Object(row.projection.clone()),
        ),
        (
            "visibility".to_owned(),
            Value::String(row.visibility_state.clone()),
        ),
    ]))
}
