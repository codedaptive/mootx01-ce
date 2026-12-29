// codechi:test zut
use crate::community::estate_lifecycle::state::ready;
use serde_json::{json, Value};

#[test]
fn ready_puts_the_estate_and_receipt_id_in_the_receipt() {
    let estate = json!({"id":"10000000-0000-0000-0000-000000000002","name":"Home","schemaVersion":"1.1"});
    assert_eq!(Value::Object(ready(estate, "30000000-0000-0000-0000-000000000001")), json!({
        "state":"ready",
        "receipt":{"estate":{"id":"10000000-0000-0000-0000-000000000002","name":"Home","schemaVersion":"1.1"},"receiptID":"30000000-0000-0000-0000-000000000001"}
    }));
}
