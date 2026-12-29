// codechi:test zut
/// The query's tokens produce the shared fixture exactly.
#[test]
fn saved_grounding_tokens_match_the_shared_fixture() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../../FactExtractionKit/Tests/Conformance/grounding_tokens_v1.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 10);
    for case in cases {
        let text = case["text"].as_str().unwrap();
        let expected: std::collections::BTreeSet<String> =
            case["tokens"].as_array().unwrap().iter().map(|t| t.as_str().unwrap().to_owned()).collect();
        assert_eq!(super::saved_grounding_tokens(text), expected, "{text}");
    }
}
