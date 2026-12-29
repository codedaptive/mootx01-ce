use std::collections::{BTreeMap, BTreeSet};
use serving_lib::JsonValue;
use aria_mcp::{estate_registry::EstateRegistry, memory_adapter::dispatch_memory};
use locus_kit::drawer::Drawer;

macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

#[path = "../memory_adapter_tests/support.rs"]
#[allow(dead_code)]
mod support;

use support::{drawer_ids, is_error, text};

const SEEDED_AT: i64 = 1_700_000_000_000;
const DISPATCHED_AT: i64 = 1_700_000_123_000;

fn run(registry: &EstateRegistry, a: &BTreeMap<String, JsonValue>, now_ms: i64) {
    let reply = dispatch_memory(a, registry, true, now_ms).expect("memory adapter must not throw");
    assert!(!is_error(&reply), "{a:?} must succeed; got {}", text(&reply));
}

fn drawer(registry: &EstateRegistry, id: &str) -> Drawer {
    let coord = registry.coord.lock().unwrap();
    coord.all_drawers(&registry.default.handle).expect("all_drawers must succeed")
        .into_iter().find(|d| d.id == id).unwrap_or_else(|| panic!("no drawer {id}"))
}

fn last_audit_physical(registry: &EstateRegistry, id: &str) -> i64 {
    let coord = registry.coord.lock().unwrap();
    coord.audit_trail(&registry.default.handle, id).expect("audit_trail must succeed")
        .last().unwrap_or_else(|| panic!("no audit event for {id}")).hlc.physical_time
}

fn only(ids: BTreeSet<String>) -> String {
    assert_eq!(ids.len(), 1, "expected one drawer, got {ids:?}");
    ids.into_iter().next().unwrap()
}

#[test]
fn memory_commands_stamp_the_dispatch_instant() {
    let rows: [(&str, BTreeMap<String, JsonValue>, bool, bool); 5] = [
        ("create", args! {"command" => "create", "path" => "/memories/c.txt", "file_text" => "alpha"}, false, true),
        ("insert", args! {"command" => "insert", "path" => "/memories/a.txt", "insert_line" => 1, "insert_text" => "beta"}, true, true),
        ("str_replace", args! {"command" => "str_replace", "path" => "/memories/a.txt", "old_str" => "alpha", "new_str" => "gamma"}, true, true),
        ("rename", args! {"command" => "rename", "old_path" => "/memories/a.txt", "new_path" => "/memories/b.txt"}, true, true),
        ("delete", args! {"command" => "delete", "path" => "/memories/a.txt"}, true, false),
    ];
    for (name, a, seeded, files_new) in rows {
        let registry = EstateRegistry::new_inmemory_bare();
        if seeded {
            run(&registry, &args! {"command" => "create", "path" => "/memories/a.txt", "file_text" => "alpha"}, SEEDED_AT);
        }
        let before = drawer_ids(&registry);
        run(&registry, &a, DISPATCHED_AT);
        let added: BTreeSet<String> = drawer_ids(&registry).difference(&before).cloned().collect();
        if files_new {
            let new_id = only(added);
            assert_eq!(drawer(&registry, &new_id).filed_at, DISPATCHED_AT, "{name}: filed_at of the new drawer");
        }
        if seeded {
            let old_id = only(before);
            assert_eq!(last_audit_physical(&registry, &old_id), DISPATCHED_AT, "{name}: withdraw stamp of the old drawer");
        }
    }
    let registry = EstateRegistry::new_inmemory_bare();
    for child in ["/memories/dir/x.txt", "/memories/dir/y.txt"] {
        run(&registry, &args! {"command" => "create", "path" => child, "file_text" => "alpha"}, SEEDED_AT);
    }
    let children = drawer_ids(&registry);
    assert_eq!(children.len(), 2, "two children filed under /memories/dir");
    run(&registry, &args! {"command" => "delete", "path" => "/memories/dir"}, DISPATCHED_AT);
    for id in children {
        assert_eq!(last_audit_physical(&registry, &id), DISPATCHED_AT, "recursive delete: withdraw stamp of {id}");
    }
}
