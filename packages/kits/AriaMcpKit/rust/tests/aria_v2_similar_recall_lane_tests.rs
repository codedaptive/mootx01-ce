// codechi:test rit
//! `moot_recall_similar` when its recipe fails: the default estate is closed in
//! the coordinator, so CognitionKit's similar-recall recipe cannot read it. The
//! refusal is `lane_unavailable`, retryable, and names the operation to retry in
//! `recovery.required_operation` (INTERFACE `moot_recall_similar` Errors). Twin of
//! the Swift test of the same name.

use aria_mcp::estate_registry::EstateRegistry;
use aria_mcp::v2::operation::V2OperationEffect;
use aria_mcp::v2::render::V2ResultMeta;
use aria_mcp::v2::similar_recall::{execute, V2SimilarRecallRequest, SIMILAR_RECALL_TOOL};
use locus_kit::adjectives::AdjectiveSensitivity;
use serde_json::json;

#[test]
fn similar_recall_recipe_failure_is_lane_unavailable() {
    let registry = EstateRegistry::new_inmemory_bare();
    registry.coord.lock().unwrap().close(&registry.default.handle).expect("the default estate closes");
    let request = V2SimilarRecallRequest { query: "a paraphrase".to_owned(), limit: 10, estate_id: None };
    let meta = V2ResultMeta::incomplete("build", "digest", V2OperationEffect::Read);

    let result = execute(request, &registry, &meta, 1_700_000_000_000, AdjectiveSensitivity::Normal)
        .expect("a recipe failure is a tool refusal, not a protocol error");
    let error = &result["structuredContent"]["error"];
    assert_eq!(result["isError"], json!(true), "a failed recipe is refused: {result}");
    assert_eq!(error["code"], json!("lane_unavailable"), "{result}");
    assert_eq!(error["retryable"], json!(true), "{result}");
    assert_eq!(error["recovery"]["required_operation"], json!(SIMILAR_RECALL_TOOL), "{result}");
}
