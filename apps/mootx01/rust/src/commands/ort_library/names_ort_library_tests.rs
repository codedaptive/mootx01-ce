// codechi:test zut
use super::names_recall_key;
use serde_json::json;

#[test]
fn names_recall_key_cases() {
    let cases = [
        ("empty", json!({}), "ort_library", false),
        ("other recall key", json!({"recall_compression": {"enabled": true}}), "ort_library", false),
        ("sibling", json!({"fact_extraction": {"ort_library": "other"}}), "ort_library", false),
        ("profiles without key", json!({"recall_compression": {"profiles": {"x": {"other": 1}}}}), "ort_library", false),
        ("root null", json!(null), "ort_library", false),
        ("recall not object", json!({"recall_compression": 7}), "ort_library", false),
        ("profiles not object", json!({"recall_compression": {"profiles": [1, 2]}}), "ort_library", false),
        ("profile not object", json!({"recall_compression": {"profiles": {"x": null}}}), "ort_library", false),
        ("top-level string", json!({"recall_compression": {"ort_library": "library"}}), "ort_library", true),
        ("top-level null", json!({"recall_compression": {"ort_library": null}}), "ort_library", true),
        ("profile key", json!({"recall_compression": {"profiles": {"a": {}, "x": {"ort_library": false}}}}), "ort_library", true),
        ("tokenizer profile key", json!({"recall_compression": {"profiles": {"mbert": {"tokenizer_json": "/t"}}}}), "tokenizer_json", true),
    ];
    for (name, input, key, expected) in cases {
        assert_eq!(names_recall_key(&input, key), expected, "{name}");
    }
}
