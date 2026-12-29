// codechi:test zut
#[test]
fn grounding_tokens_match_the_shared_fixture() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../Tests/Conformance/grounding_tokens_v1.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 10);
    for case in cases {
        let text = case["text"].as_str().unwrap();
        let expected: std::collections::HashSet<String> =
            case["tokens"].as_array().unwrap().iter().map(|t| t.as_str().unwrap().to_owned()).collect();
        assert_eq!(super::grounding_tokens(text), expected, "{text}");
    }
}
