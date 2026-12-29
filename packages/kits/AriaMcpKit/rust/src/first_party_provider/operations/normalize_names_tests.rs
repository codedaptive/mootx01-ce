// codechi:test rit
use serde_json::json;
use super::normalize_names::normalize_names;

#[test]
fn erase_aliases_are_normalized_for_the_v2_decoder() {
    let mut arguments = json!({"id":"11111111-2222-3333-4444-555555555555", "confirmed":true}).as_object().unwrap().clone();
    normalize_names("moot_erase_memory", &mut arguments);
    assert_eq!(arguments, json!({"memory_id":"11111111-2222-3333-4444-555555555555", "confirmation":true}).as_object().unwrap().clone());
}
