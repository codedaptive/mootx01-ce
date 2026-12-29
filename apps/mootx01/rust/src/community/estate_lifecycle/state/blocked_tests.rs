// codechi:test zut
use crate::community::estate_lifecycle::state::blocked;
use serde_json::{json, Value};

#[test]
fn blocked_carries_the_reason_code() {
    assert_eq!(Value::Object(blocked("estate-missing")), json!({"state":"blocked","reason":"estate-missing"}));
}
