//! `stored_session`: one completed session as the sidecar stores it.

use serde_json::{json, Value};

pub fn stored_session(kind: &str, completed_at: &str) -> Value {
    json!({"appliedActionIDs":[],"completedAt":completed_at,"completionState":"completed","completionSummary":"Morning review completed.","generatedAt":"2026-08-23T08:00:00.000Z","kind":kind,"resolvedGroupIDs":[],"reversedActionIDs":[],"sourceEstateState":"sha256:x:0"})
}
