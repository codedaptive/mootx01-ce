// codechi:test rit
//! Memory-tool drawers are BM25-searchable after the encode queue drains.

use std::collections::BTreeMap;
use serving_lib::JsonValue;
use aria_mcp::estate_registry::EstateRegistry;
use crate::test_support::SelectedV2Session;

use super::support::is_error;

// --- Memory-tool drawers are searchable after drain ---

/// Drain the Corpus encode queue through the session's coordinator: the same
/// barrier `ag16_regular_capture_becomes_bm25_searchable_after_drain` waits on
/// before it searches.
fn drain_encode(session: &SelectedV2Session) {
    session
        .coord
        .lock()
        .expect("coordinator lock")
        .await_encode_drain(&session.default.handle)
        .expect("await_encode_drain must succeed");
}

/// Run one `memory` write through the selected-v2 dispatcher and assert it succeeded.
fn memory_write(session: &SelectedV2Session, a: &BTreeMap<String, JsonValue>, step: &str) {
    let r = session.call("memory", a).expect("memory write must reach the dispatcher");
    assert!(!is_error(&r), "{step}: memory write must succeed; got: {r:?}");
}

/// Run one `moot_memory_search` through the selected-v2 dispatcher and assert it succeeded.
fn search_reply(session: &SelectedV2Session, a: &BTreeMap<String, JsonValue>, step: &str) -> serde_json::Value {
    let r = session.call("moot_memory_search", a).expect("moot_memory_search must reach the dispatcher");
    assert!(!is_error(&r), "{step}: moot_memory_search must succeed; got: {r:?}");
    r
}

/// The `memory_id` each row of a search reply names, lowercased.
fn search_row_ids(reply: &serde_json::Value) -> Vec<String> {
    reply["structuredContent"]["data"]["results"]
        .as_array()
        .expect("moot_memory_search must expose results")
        .iter()
        .filter_map(|row| row["memory_id"].as_str().map(str::to_ascii_lowercase))
        .collect()
}

/// The two search forms for `token`: the bare query, and the query scoped to
/// the `memories` wing with the `unconfirmed` filter. Returns both replies.
fn search_both(session: &SelectedV2Session, token: &str, step: &str) -> (serde_json::Value, serde_json::Value) {
    let plain = search_reply(session, &args! {"query" => token}, step);
    let scoped = search_reply(
        session,
        &args! {"query" => token, "wing" => "memories", "filter" => "unconfirmed"},
        step,
    );
    (plain, scoped)
}

/// The token every body of `/memories/searchable.md` carries: step a writes it
/// and no later write removes it. Every copy of the file holds it, so the
/// drawers that hold it are the file's copies, live and withdrawn alike.
const FILE_MARKER: &str = "zephyrquartz";

/// Ids (lowercased) of the drawers whose content holds `token`, split into
/// (live, withdrawn). A drawer is live when the adapter shows it: not
/// tombstoned, not knew-past (superseded, decayed, withdrawn, expired) and not
/// terminal (rejected, tombstoned). This is the Swift twin's rule
/// (`tombstonedAt == nil && !isKnewPast && !isTerminal`). For every raw state
/// it agrees with the adapter's `(adjective_bitmap & 0x3F) < 4`. Withdraw moves
/// the state axis and leaves `tombstoned_at` unset, so the state accessors are
/// what tell a withdrawn copy from a live one. The adapter's sensitivity clause
/// is not checked here: every drawer this gate writes is filed Normal.
fn drawers_holding(session: &SelectedV2Session, token: &str) -> (Vec<String>, Vec<String>) {
    let coord = session.coord.lock().expect("coordinator lock");
    let all = coord.all_drawers(&session.default.handle).expect("all_drawers must succeed");
    let (mut live, mut withdrawn) = (Vec::new(), Vec::new());
    for d in all.into_iter().filter(|d| d.content.contains(token)) {
        let id = d.id.to_ascii_lowercase();
        if d.tombstoned_at.is_none() && !d.is_knew_past() && !d.is_terminal() {
            live.push(id)
        } else {
            withdrawn.push(id)
        }
    }
    (live, withdrawn)
}

/// Assert that the unscoped and scoped searches for `token` both return the one
/// live drawer that holds it, and return that drawer's id. A non-empty reply is
/// not enough: the estate's charter-hint rows match a bare query, so only the
/// drawer's own id proves the drawer is searchable.
fn assert_live_drawer_found(session: &SelectedV2Session, token: &str, step: &str) -> String {
    let (live, withdrawn) = drawers_holding(session, token);
    assert_eq!(
        live.len(),
        1,
        "{step}: exactly one live drawer must hold {token} after drain; live: {live:?}, withdrawn: {withdrawn:?}"
    );
    let (plain, scoped) = search_both(session, token, step);
    for (form, reply) in [("unscoped", &plain), ("scoped", &scoped)] {
        assert!(
            search_row_ids(reply).contains(&live[0]),
            "{step}: {form} search for {token} must find the live drawer {} after drain; got: {reply:?}",
            live[0]
        );
    }
    live[0].clone()
}

/// Assert that the copy the write at `step` replaced is withdrawn: `previous` is
/// the id of the drawer the earlier write filed. The file keeps exactly one live
/// copy, and `previous` is among the withdrawn ones. The token checks alone do
/// not prove this: a step counts only the drawers that hold its own token, so an
/// older copy that stayed live would pass them.
fn assert_previous_copy_withdrawn(session: &SelectedV2Session, previous: &str, step: &str) {
    let (live, withdrawn) = drawers_holding(session, FILE_MARKER);
    assert_eq!(
        live.len(),
        1,
        "{step}: exactly one live copy of the file may remain after the write; live: {live:?}, withdrawn: {withdrawn:?}"
    );
    assert!(
        withdrawn.iter().any(|id| id == previous),
        "{step}: the drawer the write replaced ({previous}) must be withdrawn; live: {live:?}, withdrawn: {withdrawn:?}"
    );
}

/// Each memory-tool write (create, str_replace, insert, rename) files a drawer
/// that BM25 finds after the encode queue drains, through both search forms.
/// Each step uses a token no earlier step wrote, so an older drawer cannot
/// satisfy a later search. Each write after create also withdraws the copy it
/// replaces: after steps b, c and d the file has exactly one live copy, and the
/// copy the write replaced is withdrawn. The rename step also pins the row: the
/// rename withdraws the copy it supersedes, and no search row may name a withdrawn drawer.
#[test]
fn memory_tool_drawers_are_searchable_after_drain() {
    let session = SelectedV2Session::new_with_memory_enabled(EstateRegistry::new_inmemory_with(
        aria_mcp::estate_registry::EstateOpening::TRANSIENT,
    ));

    // a. create
    memory_write(
        &session,
        &args! {"command" => "create", "path" => "/memories/searchable.md", "file_text" => "zephyrquartz field notes"},
        "step a",
    );
    drain_encode(&session);
    let copy_a = assert_live_drawer_found(&session, "zephyrquartz", "step a");

    // b. str_replace introduces xylophonic; the step-a copy is withdrawn
    memory_write(
        &session,
        &args! {"command" => "str_replace", "path" => "/memories/searchable.md", "old_str" => "field notes", "new_str" => "xylophonic field notes"},
        "step b",
    );
    drain_encode(&session);
    let copy_b = assert_live_drawer_found(&session, "xylophonic", "step b");
    assert_previous_copy_withdrawn(&session, &copy_a, "step b");

    // c. insert at line 0 introduces marmalade; the step-b copy is withdrawn
    memory_write(
        &session,
        &args! {"command" => "insert", "path" => "/memories/searchable.md", "insert_line" => 0, "insert_text" => "marmalade"},
        "step c",
    );
    drain_encode(&session);
    let copy_c = assert_live_drawer_found(&session, "marmalade", "step c");
    assert_previous_copy_withdrawn(&session, &copy_b, "step c");

    // d. rename: marmalade is still found, and each row names the live drawer.
    // The step-c copy is withdrawn by the rename.
    memory_write(
        &session,
        &args! {"command" => "rename", "old_path" => "/memories/searchable.md", "new_path" => "/memories/renamed.md"},
        "step d",
    );
    drain_encode(&session);
    assert_previous_copy_withdrawn(&session, &copy_c, "step d");
    let (live, withdrawn) = drawers_holding(&session, "marmalade");
    assert_eq!(
        live.len(),
        1,
        "step d: exactly one live drawer must hold marmalade after the rename; live: {live:?}, withdrawn: {withdrawn:?}"
    );
    let (plain, scoped) = search_both(&session, "marmalade", "step d");
    for (form, reply) in [("unscoped", &plain), ("scoped", &scoped)] {
        let rows = search_row_ids(reply);
        assert!(
            rows.contains(&live[0]),
            "step d: {form} search for marmalade must return the live renamed drawer {}; got: {reply:?}",
            live[0]
        );
        assert!(
            !rows.iter().any(|id| withdrawn.contains(id)),
            "step d: {form} search for marmalade must not return a withdrawn drawer {withdrawn:?}; got: {reply:?}"
        );
    }
}
