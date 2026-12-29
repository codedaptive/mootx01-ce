// codechi:test zut
use super::first_json_object;

#[test]
fn the_generation_ends_at_its_first_complete_json_object() {
    assert_eq!(first_json_object("{\n    \"age\": []\n}\n"), Some("{\n    \"age\": []\n}"));
    assert_eq!(first_json_object("lead {\"a\": \"}\\\"{\"} trailing {\"b\": 1}"), Some("{\"a\": \"}\\\"{\"}"));
    assert_eq!(first_json_object("{\"a\": {\"b\": []}}}"), Some("{\"a\": {\"b\": []}}"));
    assert_eq!(first_json_object("{\"a\": ["), None);
    assert_eq!(first_json_object("no object"), None);
    assert_eq!(first_json_object("{\"a\": \"\u{0301}}\"} tail"), Some("{\"a\": \"\u{0301}}\"}"));
}
