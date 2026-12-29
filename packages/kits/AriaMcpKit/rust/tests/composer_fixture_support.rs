//! Composer fixture helpers shared by the unit and integration programs: the fixture path and the candidate-row decoder.

use std::path::Path;

use aria_mcp::result_composer::CandidateRowData;

pub(crate) fn fixture_path() -> std::path::PathBuf {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR must be set during cargo test");
    Path::new(&manifest_dir)
        .parent()                               // AriaMcpKit/
        .expect("parent of rust/ must exist")
        .join("Tests/Conformance/composer_fixtures.json")
}

/// Decode one CandidateRowData from a fixture row JSON object.
/// Row format: uuid · subject · bestSpan · sscFacts · eventTime · score (S1).
pub(crate) fn decode_candidate_row(json: &serde_json::Value) -> CandidateRowData {
    let id = json["id"].as_str().unwrap_or("").to_string();
    let subject = json["subject"].as_str().map(|s| s.to_string());
    let best_span = json["bestSpan"].as_str().map(|s| s.to_string());
    let ssc_facts = json["sscFacts"].as_str().map(|s| s.to_string());
    let event_time = json["eventTime"].as_str().unwrap_or("").to_string();
    let score = json["score"].as_f64();

    CandidateRowData {
        id,
        subject,
        best_span,
        span_text: None,
        ssc_facts,
        event_time,
        score,
        room: json["room"].as_str().map(|s| s.to_string()),
        retrieval_source: json["retrievalSource"].as_str().map(|s| s.to_string()),
        distilled: json["distilled"].as_str().map(|s| s.to_string()),
        representation: json["representation"].as_str().map(|s| s.to_string()),
        tier: json["tier"].as_str().map(|s| s.to_string()),
        estate_id: json["estateID"].as_str().map(|s| s.to_string()),
        content: json["content"].as_str().map(|s| s.to_string()),
        extents: json["extents"].as_array().map(|arr| {
            arr.iter().filter_map(|e| e.as_str().map(|s| s.to_string())).collect()
        }),
        exemplars: json["exemplars"].as_array().map(|arr| {
            arr.iter().filter_map(|e| e.as_str().map(|s| s.to_string())).collect()
        }),
    }
}
