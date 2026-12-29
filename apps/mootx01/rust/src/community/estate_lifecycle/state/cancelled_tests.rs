// codechi:test zut
use crate::community::estate_lifecycle::state::cancelled;
use serde_json::{json, Value};

#[test]
fn cancelled_carries_whether_it_is_resumable() {
    assert_eq!(Value::Object(cancelled(true)), json!({"state":"cancelled","resumable":true}));
    assert_eq!(Value::Object(cancelled(false)), json!({"state":"cancelled","resumable":false}));
}
