// codechi:test zut
use super::object;
use serde_json::{json, Value};

#[test]
fn object_keeps_an_objects_fields_and_empties_anything_else() {
    assert_eq!(Value::Object(object(json!({"state":"blocked","reason":"x"}))), json!({"reason":"x","state":"blocked"}));
    assert!(object(json!(["state"])).is_empty());
    assert!(object(json!("state")).is_empty());
}
