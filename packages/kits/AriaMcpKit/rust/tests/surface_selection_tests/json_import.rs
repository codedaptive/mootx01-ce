// codechi:test rit
//! `moot_json_import` and its opt-in `return_id_map` block.

use std::fs;
use std::sync::Arc;

use crate::dispatch_support::{v2_dispatcher, MonitoringProbe};
use crate::scratch::ScratchDir;

use super::contradictions_support::call;

#[test]
fn v2_json_import_return_id_map_appends_a_second_text_block() {
    // The catalog advertises return_id_map on moot_json_import. This proves the
    // live v2 path honours it: true appends a second content block carrying the
    // id_map JSON, absent leaves the reply at the single prose receipt.
    //
    // Two distinct seeds, because re-importing one seed into the same estate is
    // not a fresh write and the lower refuses it.
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let scratch = ScratchDir::new("aria-v2-idmap");
    let write_seed = |record: &str| {
        let path = scratch.join(format!("{}.json", uuid::Uuid::new_v4()));
        fs::write(&path, format!(
            r#"{{"format_version":1,"name":"idmap","records":[{{"id":"{record}","content":"id map seed {record}","event_time":"2026-09-09T00:00:00Z","room":"handoff/room","exportability":"public"}}]}}"#
        )).expect("write id_map seed");
        path
    };

    // Absent return_id_map: exactly one content block, the prose receipt.
    let plain_seed = write_seed("plain");
    let plain = call(&dispatcher, "moot_json_import", serde_json::json!({
        "path": plain_seed.display().to_string(),
    }));
    assert_eq!(plain["result"]["isError"], false, "{plain}");
    let plain_content = plain["result"]["content"].as_array().expect("content array");
    assert_eq!(
        plain_content.len(), 2,
        "absent return_id_map leaves the receipt and the serialized payload only, no id_map block; got {plain_content:?}",
    );

    assert!(plain["result"]["structuredContent"]["data"].get("id_map").is_none(),
        "the structured id_map is opt-in: {plain}");
    let false_seed = write_seed("explicit-false");
    let without_map = call(&dispatcher, "moot_json_import", serde_json::json!({
        "path": false_seed.display().to_string(), "return_id_map": false,
    }));
    assert_eq!(without_map["result"]["isError"], false, "{without_map}");
    assert!(without_map["result"]["structuredContent"]["data"].get("id_map").is_none());
    assert_eq!(without_map["result"]["content"].as_array().unwrap().len(), 2);

    // return_id_map:true: a second block whose text is the exact id_map JSON.
    let mapped_seed = write_seed("seed/mapped");
    let with_map = call(&dispatcher, "moot_json_import", serde_json::json!({
        "path": mapped_seed.display().to_string(),
        "return_id_map": true,
    }));
    assert_eq!(with_map["result"]["isError"], false, "{with_map}");
    let content = with_map["result"]["content"].as_array().expect("content array");
    assert_eq!(
        content.len(), 3,
        "return_id_map:true: receipt, id_map block, serialized payload; got {content:?}",
    );
    assert_eq!(content[1]["type"], "text");

    // Assert on the block's TEXT, not merely on the array length: a length check
    // passes even when the block carries the wrong payload. The record id carries
    // a slash on purpose: serde_json must leave it unescaped, matching Swift's
    // .withoutEscapingSlashes. An escaped \\/ here would be a port divergence.
    let drawer_id = with_map["result"]["structuredContent"]["data"]["id_map"]["seed/mapped"]
        .as_str().expect("id_map must map the seed record id to its drawer id").to_owned();
    assert_eq!(drawer_id, drawer_id.to_lowercase(), "drawer ids are canonical lowercase");
    let expected = format!("{{\"id_map\":{{\"seed/mapped\":\"{drawer_id}\"}}}}");
    assert_eq!(
        content[1]["text"].as_str().expect("second block must be text"),
        expected,
        "second block text must be the exact id_map JSON",
    );
}

// ---------------------------------------------------------------------------
// id_map second block key ordering with two records (reverse-sorted seed)
// ---------------------------------------------------------------------------

/// Seeding two records whose IDs are in reverse-sorted order and asserting
/// the emitted id_map second block lists them sorted pins the BTreeMap-collect
/// path in surface.rs that enforces sort order regardless of insert order.
#[test]
fn v2_json_import_id_map_two_records_sorted() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));

    // Two records with intentionally reverse-sorted IDs.
    // "zeta/b" sorts AFTER "alpha/a"; the emitted block must list "alpha/a" first.
    let scratch = ScratchDir::new("aria-v2-idmap-two");
    let path = scratch.join("seed.json");
    fs::write(&path, r#"{"format_version":1,"name":"ordering","records":[
        {"id":"zeta/b","content":"ordering test zeta","event_time":"2026-09-09T00:00:00Z","room":"handoff/room","exportability":"public"},
        {"id":"alpha/a","content":"ordering test alpha","event_time":"2026-09-09T00:00:00Z","room":"handoff/room","exportability":"public"}
    ]}"#).expect("write two-record seed");

    let result = call(&dispatcher, "moot_json_import", serde_json::json!({
        "path": path.display().to_string(),
        "return_id_map": true,
    }));

    assert_eq!(result["result"]["isError"], false, "two-record import must succeed; got {result}");

    let content = result["result"]["content"].as_array()
        .expect("content must be an array");
    assert_eq!(
        content.len(), 3,
        "two-record import with return_id_map:true: receipt, id_map block, serialized payload; got {content:?}"
    );

    // Recover the drawer IDs from structured data.
    let id_map = &result["result"]["structuredContent"]["data"]["id_map"];
    let alpha_id = id_map["alpha/a"].as_str()
        .expect("id_map must contain alpha/a");
    let zeta_id = id_map["zeta/b"].as_str()
        .expect("id_map must contain zeta/b");

    // The second block text must have alpha/a before zeta/b (sorted keys).
    let expected = format!("{{\"id_map\":{{\"alpha/a\":\"{alpha_id}\",\"zeta/b\":\"{zeta_id}\"}}}}");
    let actual = content[1]["text"].as_str()
        .expect("second block must be a text value");
    assert_eq!(
        actual, expected,
        "id_map block keys must be in sorted order"
    );
}
