// codechi:test zut
//! Tests of the span text against the shared span-text vectors.

#[derive(serde::Deserialize)]
struct SpanTextVectors {
    cases: Vec<SpanTextCase>,
}

#[derive(serde::Deserialize)]
struct SpanTextCase {
    name: String,
    content: String,
    start: usize,
    end: usize,
    #[serde(rename = "contentVersion")]
    content_version: String,
    expected: Option<String>,
}

#[test]
fn span_text_shared_vectors() {
    let vectors: SpanTextVectors = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../Tests/Fixtures/span_text_vectors.json"
    )))
    .unwrap();
    assert_eq!(vectors.cases.len(), 11);
    for case in &vectors.cases {
        assert_eq!(
            super::span_text(&case.content, case.start, case.end, &case.content_version),
            case.expected.as_deref(),
            "{}",
            case.name
        );
    }
}
