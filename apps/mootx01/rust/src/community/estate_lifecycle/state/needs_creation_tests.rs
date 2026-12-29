// codechi:test zut
use crate::community::estate_lifecycle::state::needs_creation;
use serde_json::{json, Value};

#[test]
fn needs_creation_is_the_bare_state() {
    assert_eq!(Value::Object(needs_creation()), json!({"state":"needsCreation"}));
}
