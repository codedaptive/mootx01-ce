// codechi:test zit
//! The typed recall recipe family is selected and strict.

use std::sync::Arc;

use crate::dispatch_support::{v2_dispatcher, MonitoringProbe};

use super::contradictions_support::call;

#[test]
fn v2_recall_recipe_family_is_selected_and_strict_before_legacy_dispatch() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let names = [
        "moot_recall_precise", "moot_recall_temporal", "moot_recall_connected", "moot_recall_scoped",
        "moot_recall_composed", "moot_recall_shaped", "moot_recall_distilled", "moot_recall_vague", "moot_recall_walk",
    ];
    for name in names {
        let rejected = call(&dispatcher, name, serde_json::json!({"query": "typed recall", "legacy": true}));
        assert_eq!(rejected["error"]["code"], -32602, "{name}: {rejected}");
        assert_eq!(rejected["error"]["data"]["code"], "invalid_argument");
    }

    let temporal = call(&dispatcher, "moot_recall_temporal", serde_json::json!({"query": "typed recall", "window": "loose"}));
    assert_eq!(temporal["result"]["structuredContent"]["tool"], "moot_recall_temporal");
    assert_eq!(temporal["result"]["structuredContent"]["meta"]["effect"], "read");
}
