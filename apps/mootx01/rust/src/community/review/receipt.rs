//! `receipt`: a completed review session's durable receipt.

use serde_json::{json, Value};

pub(super) fn receipt(session_id: &str, completed_at: &str, summary: &str) -> Value {
    json!({"sessionID": session_id, "completedAt": completed_at, "summary": summary})
}

#[cfg(test)] #[path = "receipt_tests.rs"] mod tests;
