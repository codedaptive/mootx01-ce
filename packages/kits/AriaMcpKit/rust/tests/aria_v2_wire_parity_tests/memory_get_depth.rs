// codechi:test rit
use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serde_json::json;

use super::support::{call, data, file_api, get_depth, get_full, is_success, link_api};

// ---------------------------------------------------------------------------
// A2 — depth:full must emit "tunnels": [] when no tunnels are linked.
//
// The field is Option<Vec<…>> with skip_serializing_if = "Option::is_none", so
// depth:full with no tunnels emits Some([]) → "tunnels": [].
// ---------------------------------------------------------------------------

#[test]
fn depth_full_always_emits_tunnels_key_even_when_no_tunnels_linked() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);

    let id = file_api(&dispatcher, "Isolated — no tunnels.", None);
    let mem = get_full(&dispatcher, &id);

    assert_eq!(
        mem["tunnels"], json!([]),
        "depth:full must emit 'tunnels': [] when no tunnels linked; got: {:?}", mem["tunnels"]
    );
}

#[test]
fn depth_full_emits_tunnels_key_when_tunnels_are_linked() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let a = file_api(&dispatcher, "A with tunnel.", None);
    let b = file_api(&dispatcher, "B with tunnel.", None);
    link_api(&dispatcher, &a, &b, "references");
    let mem = get_full(&dispatcher, &a);
    assert_eq!(
        mem["tunnels"].as_array().map(|v| v.len()),
        Some(1),
        "depth:full with one tunnel must emit one-element array; got: {:?}", mem["tunnels"]
    );
}

#[test]
fn depth_subject_carries_no_tunnels_key() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let a = file_api(&dispatcher, "A subject test.", None);
    let b = file_api(&dispatcher, "B subject test.", None);
    link_api(&dispatcher, &a, &b, "references");
    let mem = get_depth(&dispatcher, &a, "subject");
    assert!(
        mem.get("tunnels").is_none(),
        "depth:subject must carry no tunnels key; got: {:?}", mem.get("tunnels")
    );
}

#[test]
fn depth_distilled_carries_no_tunnels_key() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let a = file_api(&dispatcher, "A distilled test.", None);
    let b = file_api(&dispatcher, "B distilled test.", None);
    link_api(&dispatcher, &a, &b, "references");
    let mem = get_depth(&dispatcher, &a, "distilled");
    assert!(
        mem.get("tunnels").is_none(),
        "depth:distilled must carry no tunnels key; got: {:?}", mem.get("tunnels")
    );
}

#[test]
fn depth_distilled_matches_attributed_oracle_for_single_and_batch() {
    assert_eq!(aria_mcp::recall_distillation::CONVERTER,
        context_distill_lib::converter::ContextDistillConverter::IntentSpanV23Attributed);
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../libs/ContextDistillLib/Tests/ContextDistillLibTests/Vectors/debug7-intent-span-v23-attributed.jsonl");
    let text = std::fs::read_to_string(path).unwrap();
    let oracle: serde_json::Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    let source = oracle["original"].as_str().unwrap();
    let expected = oracle["ai_text"].as_str().unwrap();
    assert_eq!(oracle["applied_enrichment_trailer"], "");
    assert!(expected.chars().count() > 512);
    assert_ne!(expected, source);
    assert_ne!(expected, aria_mcp::v2::render::compact_text(source));
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let filed = call(&dispatcher, "moot_file_memory", json!({"content":source,"subject":"Attributed distillation oracle","location":"converter-parity"}));
    assert!(is_success(&filed));
    let id = data(&filed)["memory_id"].as_str().unwrap();
    for args in [json!({"memory_id":id,"depth":"distilled"}), json!({"memory_ids":[id],"depth":"distilled"})] {
        let result = call(&dispatcher, "moot_memory_get", args);
        let row = &data(&result)["memories"][0];
        assert_eq!(row["distilled"], expected);
        assert!(row.get("content").is_none());
    }
}

#[test]
fn depth_skim_is_output_only_and_keeps_full_fetch_available() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let source = format!("{}\n\nTAIL_ONLY_MARKER {}", "Opening conference fact. ".repeat(12), "detail ".repeat(80));
    let filed = call(&dispatcher, "moot_file_memory", json!({"content":source, "subject":"Conference facts", "location":"wire-parity-tests"}));
    assert!(is_success(&filed), "file failed: {filed}");
    let id = data(&filed)["memory_id"].as_str().unwrap().to_owned();
    let mem = get_depth(&dispatcher, &id, "skim");
    assert!(mem.get("content").is_none());
    assert!(mem.get("distilled").is_none());
    assert!(mem.get("tunnels").is_none());
    assert_eq!(mem["skim"]["complete"], false);
    assert_eq!(mem["skim"]["budgetHonored"], true);
    assert!(!mem["skim"].to_string().contains("TAIL_ONLY_MARKER"));
    assert!(mem["skim"]["savings"].as_str().unwrap().starts_with("🌱"));
    assert_eq!(mem["fetch"]["arguments"]["memory_id"], id);
    let response = call(&dispatcher, "moot_memory_get", json!({"memory_id":id,"depth":"skim"}));
    let display = response["result"]["content"][0]["text"].as_str().unwrap();
    assert!(display.contains(mem["skim"]["savings"].as_str().unwrap()));
    assert!(display.contains("budgetHonored: true"));
    let full = get_full(&dispatcher, &id);
    // Content is stored trimmed to match the Swift port's decoder.
    assert_eq!(full["content"], source.trim());
    assert!(full.get("skim").is_none());
}
