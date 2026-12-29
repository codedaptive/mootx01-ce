// codechi:test rit
//! Port parity: every memory-tool write records the default embedding id.

use std::collections::BTreeMap;
use serving_lib::JsonValue;

use super::support::{create_through_call, expect_ok, live_drawer_at, memory_call, session_with_memory};

// --- Embedding id ---

#[test]
fn memory_tool_drawers_record_default_embedding_id() {
    let session = session_with_memory();
    let recorded = |path: &str| -> String {
        live_drawer_at(&session, path)
            .unwrap_or_else(|| panic!("no live drawer at {path}"))
            .embedding_model_id
    };
    create_through_call(&session, "/memories/e.txt", "a");
    assert_eq!(recorded("/memories/e.txt"), "default", "after create");
    expect_ok(
        memory_call(&session, &args! {"command" => "str_replace", "path" => "/memories/e.txt", "old_str" => "a", "new_str" => "b"}),
        "str_replace a with b",
    );
    assert_eq!(recorded("/memories/e.txt"), "default", "after str_replace");
    expect_ok(
        memory_call(&session, &args! {"command" => "insert", "path" => "/memories/e.txt", "insert_line" => 1, "insert_text" => "c"}),
        "insert c after line 1",
    );
    assert_eq!(recorded("/memories/e.txt"), "default", "after insert");
    expect_ok(
        memory_call(&session, &args! {"command" => "rename", "old_path" => "/memories/e.txt", "new_path" => "/memories/e2.txt"}),
        "rename e.txt to e2.txt",
    );
    assert_eq!(recorded("/memories/e2.txt"), "default", "after rename");
}
