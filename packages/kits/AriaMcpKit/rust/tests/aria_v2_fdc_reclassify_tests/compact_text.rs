// codechi:test zit
use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};

use super::support::{call, data, is_success};

// ---------------------------------------------------------------------------
// v2 compact text report
// ---------------------------------------------------------------------------

/// The compact reply does not expose launch context.
#[test]
fn reclassify_compact_text_omits_estate_and_includes_default_mode() {
    let registry = EstateRegistry::new_inmemory();
    let estate_name = registry.default.estate_name.clone();
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);
    let result = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({}));
    assert!(is_success(&result));
    let text = result["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.starts_with("fdc_reclassify complete.\n"));
    assert!(!text.contains(&estate_name));
    assert!(!text.contains("estate:"));
    assert!(data(&result).get("estate_id").is_none());
    assert_eq!(data(&result)["mode"], "suspectOnly");
    assert!(text.contains("\nmode: suspectOnly\n"));
}

/// An explicit limit and mode are not echoed in compact text.
#[test]
fn reclassify_compact_text_omits_explicit_mode_limit_and_estate() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);
    let result = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({"limit": 5, "mode": "all"}));
    assert!(is_success(&result));
    let text = result["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.starts_with("fdc_reclassify complete.\n"));
    assert!(!text.contains("(limit 5)"));
    assert!(!text.contains("estate:"));
    assert!(!text.contains("\nmode:"));
    assert!(data(&result).get("mode").is_none());
    assert!(data(&result).get("estate_id").is_none());
}
