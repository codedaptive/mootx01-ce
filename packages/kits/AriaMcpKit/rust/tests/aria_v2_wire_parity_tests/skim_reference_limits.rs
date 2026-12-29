// codechi:test rit
use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use cognition_kit::distilled_savings_text;
use context_distill_lib::{complete_content::ReferenceExpansionLimits, passage_views};
use genius_locus_kit::hydration_representation::distilled_rendering;
use serde_json::json;

use super::support::{call, data, get_depth, get_full, is_success};

// ---------------------------------------------------------------------------
// Skim honours the Dispatcher's injected reference-expansion limits.
//
// The skim is rendered with the bounds the Dispatcher was built with
// (`with_reference_expansion_limits`). Generous bounds let the repeated lines
// expand into [[TSREF:...]] markers; restrictive bounds refuse the expansion,
// so the skim shows the source. The full fetch never carries a skim.
// ---------------------------------------------------------------------------

/// A heading, then one long line repeated 30 times, then a closing sentence.
fn repeated_review_source() -> String {
    const LINE: &str = "The quarterly review covered the reactor schedule, the uptime figures, and the staffing plan in detail for the whole group.\n";
    format!("## Review\n{}Review complete.", LINE.repeat(30))
}

fn dispatcher_with_limits(limits: ReferenceExpansionLimits) -> Dispatcher {
    Dispatcher::new(EstateRegistry::new_inmemory(), "ARIA_MCP_Rust", "test", "test-serial", None)
        .with_reference_expansion_limits(limits)
}

fn file_long_content(dispatcher: &Dispatcher, content: &str) -> String {
    let filed = call(dispatcher, "moot_file_memory", json!({
        "content": content, "subject": "Repeated review", "location": "wire-parity-tests",
    }));
    assert!(is_success(&filed), "file failed: {filed}");
    data(&filed)["memory_id"].as_str().expect("memory_id").to_owned()
}

fn get_batch_depth(dispatcher: &Dispatcher, memory_id: &str, depth: &str) -> serde_json::Value {
    let result = call(dispatcher, "moot_memory_get", json!({
        "memory_ids": [memory_id], "depth": depth,
    }));
    assert!(is_success(&result), "batch memory_get at {depth} must succeed: {result}");
    data(&result)["memories"][0].clone()
}

/// Asserts a memory row carries exactly the four-key skim object for the given
/// preview, and no content, distilled or tunnels key.
fn assert_skim_row(row: &serde_json::Value, text: &str, complete: bool, budget_honored: bool, savings: &str) {
    let skim = row["skim"].as_object().expect("skim object");
    assert_eq!(skim.len(), 4, "skim carries exactly text, complete, budgetHonored, savings: {skim:?}");
    assert_eq!(row["skim"]["text"], text);
    assert_eq!(row["skim"]["complete"], complete);
    assert_eq!(row["skim"]["budgetHonored"], budget_honored);
    assert_eq!(row["skim"]["savings"], savings);
    assert!(row.get("content").is_none());
    assert!(row.get("distilled").is_none());
    assert!(row.get("tunnels").is_none());
}

#[test]
fn depth_skim_honours_supplied_reference_expansion_limits() {
    let source = repeated_review_source();
    let generous = ReferenceExpansionLimits::new(8_388_608, 64);

    // Generous bounds: the expansion runs, and the skim previews the expanded text.
    let generous_dispatcher = dispatcher_with_limits(generous);
    let generous_id = file_long_content(&generous_dispatcher, &source);
    let reduced = distilled_rendering(&source, generous);
    assert!(reduced.contains("[[TSREF:"), "generous bounds must expand the repeats: {reduced}");
    let view = passage_views::skim(&reduced, "", 512, false).expect("fixed positive skim budget");
    let savings = distilled_savings_text(&source, &reduced, true, Some(view.text.as_str()));
    let single = get_depth(&generous_dispatcher, &generous_id, "skim");
    let batch = get_batch_depth(&generous_dispatcher, &generous_id, "skim");
    assert_skim_row(&single, &view.text, view.complete, view.budget_honored, &savings);
    assert_skim_row(&batch, &view.text, view.complete, view.budget_honored, &savings);
    assert_eq!(single["skim"], batch["skim"]);
    assert_ne!(single["skim"]["text"], source.as_str());
    let full = get_full(&generous_dispatcher, &generous_id);
    assert_eq!(full["content"], source.trim());
    assert!(full.get("skim").is_none());

    // Restrictive bounds: the expansion is refused, so the source is one intact group
    // over the budget. The skim returns it whole with complete=true and budgetHonored=false.
    for restrictive in [ReferenceExpansionLimits::new(1, 64), ReferenceExpansionLimits::new(8_388_608, 1)] {
        let restrictive_dispatcher = dispatcher_with_limits(restrictive);
        let restrictive_id = file_long_content(&restrictive_dispatcher, &source);
        let restrictive_savings = distilled_savings_text(&source, &source, true, Some(source.as_str()));
        let single = get_depth(&restrictive_dispatcher, &restrictive_id, "skim");
        let batch = get_batch_depth(&restrictive_dispatcher, &restrictive_id, "skim");
        assert_skim_row(&single, &source, true, false, &restrictive_savings);
        assert_skim_row(&batch, &source, true, false, &restrictive_savings);
        let full = get_full(&restrictive_dispatcher, &restrictive_id);
        assert_eq!(full["content"], source.trim());
        assert!(full.get("skim").is_none());
    }
}
