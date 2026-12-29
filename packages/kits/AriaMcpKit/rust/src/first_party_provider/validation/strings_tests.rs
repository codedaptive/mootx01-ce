// codechi:test zut
use super::strings;
use serde_json::json;

#[test]
fn strings_selects_only_string_members_in_array_order() {
    assert_eq!(strings(&json!(["alpha", 1, null, "beta"])).collect::<Vec<_>>(), ["alpha", "beta"]);
    assert!(strings(&json!({"key":"value"})).next().is_none());
}
