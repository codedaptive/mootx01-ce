// codechi:test zit
// ---------------------------------------------------------------------------
// Unit tests — execute_memory_search answer block injection
// ---------------------------------------------------------------------------
//
// These tests call execute_memory_search directly with a fake service that
// returns a V2MemorySearchResult carrying an answer_block. They prove the
// four compact text header lines (answer, confidence, [citations,] signals)
// and the data.answer object in the JSON response are wired correctly.

use crate::{
    sensitivity_grant_ledger::SensitivityGrantLedger,
    surfaced_recall_ledger::SurfacedRecallLedger,
};

use super::{execute_memory_search, V2AnswerMode, V2MemorySearchRequest, V2SearchTarget};
use super::test_support::{deps, FakeAnswerService, FixedClock, PermitAll};

/// Injecting a V2MemorySearchResult with a non-None answer_block must
/// produce four compact text header lines: answer, confidence, citations,
/// signals — followed by the found-N footer.
#[test]
fn answer_block_produces_four_header_lines_and_data_answer_object() {
    let service = FakeAnswerService;
    let auth = PermitAll;
    let clock = FixedClock;
    let sensitivity = SensitivityGrantLedger::new();
    let ledger = SurfacedRecallLedger::new();
    let d = deps(&service, &auth, &clock, &sensitivity, &ledger);

    let request = V2MemorySearchRequest {
        estate_id: None,
        target: V2SearchTarget::Query("answer-block-test".to_owned()),
        limit: 20,
        filter: None,
        wing: None,
        media_type: None,
        explain: None,
        door: None,
        scoring: None,
        ordering: None,
        frontier_k: None,
        formula: None,
        formula_params: std::collections::HashMap::new(),
        // answer:always so the renderer exercises the answer block path.
        answer: Some(V2AnswerMode::Always),
    };

    let result = execute_memory_search(request, &d).expect("execute must succeed");

    // Compact text: answer on line 1, confidence on line 2,
    // citations on line 3, signals on line 4, found-N on line 5.
    let text = result["content"][0]["text"].as_str().unwrap_or("");
    assert!(text.starts_with("answer: fake synthesized answer\n"),
        "compact text must start with answer line; got: {text:?}");
    assert!(text.contains("\nconfidence: intermediate\n"),
        "compact text must contain confidence line; got: {text:?}");
    assert!(text.contains("\ncitations: "),
        "compact text must contain citations line; got: {text:?}");
    assert!(text.contains("\nsignals: margin=0.9 lane_agreement=0.8 dense_spread=0.7 containment=true\n"),
        "compact text must contain signals line with injected values; got: {text:?}");
    assert!(text.contains("found 0 candidate memories"),
        "compact text must end with found-N footer; got: {text:?}");

    // Structured data.answer lives in structuredContent.data.answer (v2 envelope).
    let answer_obj = &result["structuredContent"]["data"]["answer"];
    assert!(!answer_obj.is_null(), "data.answer must be present; got: {result:?}");
    assert_eq!(answer_obj["text"], serde_json::json!("fake synthesized answer"),
        "data.answer.text must match injected answer; got: {answer_obj:?}");
    assert_eq!(answer_obj["confidence"], serde_json::json!("intermediate"),
        "data.answer.confidence must match injected level; got: {answer_obj:?}");
    assert_eq!(result["isError"], serde_json::json!(false),
        "execute must produce a non-error result; got: {result:?}");
}
