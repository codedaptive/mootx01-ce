//! The public projection of one listed memory, with its subject capped.

use serde_json::{Map, Value};
use uuid::Uuid;

/// Unicode-scalar bound on a compact memory-list subject in the response.
const COMPACT_SUBJECT_SCALAR_LIMIT: usize = 512;

/// Construct the complete public projection from already validated storage
/// fields. Exposed only within this crate so the production-provider vectors
/// can prove Unicode capping and filter-specific omission before revisioning.
pub(crate) fn public_projection(
    memory_id: Uuid,
    event_time_iso: &str,
    provenance: Option<&str>,
    subject: Option<&str>,
    omit_provenance: bool,
) -> Map<String, Value> {
    let mut projection = Map::from_iter([(
        "fetch".to_owned(),
        Value::Object(Map::from_iter([
            (
                "tool".to_owned(),
                Value::String("moot_memory_get".to_owned()),
            ),
            (
                "arguments".to_owned(),
                Value::Object(Map::from_iter([(
                    "memory_id".to_owned(),
                    Value::String(memory_id.hyphenated().to_string()),
                )])),
            ),
        ])),
    )]);
    // Every list row carries when its event happened.
    projection.insert(
        "event_time".to_owned(),
        Value::String(event_time_iso.to_owned()),
    );
    if !omit_provenance {
        if let Some(provenance) = provenance {
            projection.insert(
                "provenance".to_owned(),
                Value::String(provenance.to_owned()),
            );
        }
    }
    if let Some(subject) = subject {
        projection.insert(
            "subject".to_owned(),
            Value::String(subject.chars().take(COMPACT_SUBJECT_SCALAR_LIMIT).collect()),
        );
    }
    projection
}
