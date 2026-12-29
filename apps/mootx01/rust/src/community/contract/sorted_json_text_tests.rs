// codechi:test zut
use crate::community::contract::sorted_json_text;
use serde_json::json;

#[test]
fn sorted_text_sorts_objects_inside_arrays() {
    let value = json!({"b": [{"z": true, "a": null}], "a": 2});
    assert_eq!(sorted_json_text(&value), r#"{"a":2,"b":[{"a":null,"z":true}]}"#);
}

#[test]
fn community_text_frame_sorts_recursively_and_escapes_slashes() {
    let value = json!({"z":"a/b é","a":{"z":"/","a":1}});
    assert_eq!(sorted_json_text(&value), r#"{"a":{"a":1,"z":"\/"},"z":"a\/b é"}"#);
}
