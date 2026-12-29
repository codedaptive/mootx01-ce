//! Shared setup for the harness_memory tests: the `DaemonHttp` mock, v2 response
//! builders, canned refusal frames and the recorded plugin fixtures.
//!
//! One setup file for the whole test folder (small-files rule 4), so it may pass
//! 150 lines.

use super::super::*;
use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

// ── Mock HTTP client ──────────────────────────────────────────────────────

/// Canned-response mock for `DaemonHttp`.
///
/// Queued responses are popped in order. When the queue is exhausted, a
/// generic 200 success is returned. Every frame sent is captured as a
/// parsed `Value` in `calls` so tests can assert the real tool names and
/// argument keys.
pub struct MockDaemon {
    alive: bool,
    responses: Mutex<VecDeque<(u16, Vec<u8>)>>,
    /// Every JSON-RPC frame sent to the mock, in order. Parsed for assertions.
    pub calls: Mutex<Vec<Value>>,
    pub alive_calls: AtomicUsize,
}

impl MockDaemon {
    pub(super) fn alive(responses: Vec<(u16, &str)>) -> Self {
        MockDaemon {
            alive: true,
            responses: Mutex::new(
                responses
                    .into_iter()
                    .map(|(s, b)| (s, b.as_bytes().to_vec()))
                    .collect(),
            ),
            calls: Mutex::new(Vec::new()),
            alive_calls: AtomicUsize::new(0),
        }
    }
    pub(super) fn dead() -> Self {
        MockDaemon {
            alive: false,
            responses: Mutex::new(VecDeque::new()),
            calls: Mutex::new(Vec::new()),
            alive_calls: AtomicUsize::new(0),
        }
    }
}

impl DaemonHttp for MockDaemon {
    fn alive(&self, _port: u16) -> bool {
        self.alive_calls.fetch_add(1, Ordering::SeqCst);
        self.alive
    }
    fn post_frame(&self, _port: u16, frame: &[u8]) -> io::Result<(u16, Vec<u8>)> {
        // Capture every frame for test assertions.
        if let Ok(v) = serde_json::from_slice::<Value>(frame) {
            self.calls.lock().unwrap().push(v);
        }
        let mut q = self.responses.lock().unwrap();
        if let Some((status, body)) = q.pop_front() {
            Ok((status, body))
        } else {
            Ok((200, br#"{"result":{"content":[{"text":"ok"}]}}"#.to_vec()))
        }
    }
}

// ── Response builders for the v2 envelope ─────────────────────────────────

/// A memory file body in the shape Claude Code writes: a YAML block with
/// `name`, `description` and a `metadata:` mapping, then the prose.
pub(super) const SHAPE1_BODY: &str = "---\nname: bob-viewport\ndescription: \"wide\"\nmetadata:\n  node_type: memory\n  type: user\n  originSessionId: ca2fd6e7\n---\nbody\n";

/// Build a `moot_memory_get` body holding the given `(id, room, content, state)` records.
pub(super) fn get_body(records: &[(&str, &str, &str, &str)]) -> String {
    let memories: Vec<Value> = records
        .iter()
        .map(|(id, room, content, state)| json!({
            "memory_id": id,
            "placement": {"wing": "Agentic Memory", "room": room},
            "content": content,
            "event_time": "2026-09-09T00:00:00Z",
            "state": state,
        }))
        .collect();
    json!({"jsonrpc": "2.0", "id": 1, "result": {"structuredContent": {"data": {"memories": memories}, "surface_version": "v2", "tool": "moot_memory_get"}, "isError": false}}).to_string()
}

/// Build a `moot_memory_list` body with one row per id.
pub(super) fn list_body(ids: &[&str], has_more: bool, next_cursor: Option<&str>) -> String {
    let memories: Vec<Value> = ids
        .iter()
        .map(|id| json!({
            "memory_id": id,
            "fetch": {"tool": "moot_memory_get", "arguments": {"memory_id": id}},
            "subject": "s",
            "provenance": "imported",
        }))
        .collect();
    let mut data = json!({"memories": memories, "has_more": has_more, "revision": 1});
    if let Some(c) = next_cursor {
        data["next_cursor"] = json!(c);
    }
    json!({"jsonrpc": "2.0", "id": 1, "result": {"structuredContent": {"data": data, "surface_version": "v2", "tool": "moot_memory_list"}, "isError": false}}).to_string()
}

pub(super) fn three_project_daemon() -> MockDaemon {
    let list_resp = list_body(&["id-a", "id-b", "id-z"], false, None);
    let get_resp = get_body(&[
        ("id-a", "harness-import/alpha/a.md", "alpha\n", "active"),
        ("id-b", "harness/alpha/b.md", "beta\n", "active"),
        ("id-z", "harness-import/Zed/z.md", "zed\n", "active"),
    ]);
    MockDaemon::alive(vec![(200, list_resp.as_str()), (200, get_resp.as_str())])
}

/// A JSON-RPC error body (HTTP 200): what the server answers for an unknown
/// or superseded `memory_id`.
pub(super) const RPC_ERROR_BODY: &str = r##"{"jsonrpc":"2.0","id":1,"error":{"code":-32602,"message":"unknown memory_id"}}"##;

/// Tool names of every frame the mock received, in order.
pub(super) fn call_names(daemon: &MockDaemon) -> Vec<String> {
    daemon.calls.lock().unwrap().iter()
        .map(|c| c["params"]["name"].as_str().unwrap_or("").to_string())
        .collect()
}

// ── Settings merge ────────────────────────────────────────────────────────

pub(super) const HOOK_PATH: &str = "/home/user/.mootx01/hooks/capture-harness-memory.sh";

// v2 list response: memories[] rows carry only memory_id/fetch/subject/provenance.
// Location and content come from a follow-up moot_memory_get call (estate_get).
// These response shapes are derived from the captured v2 binary fixtures.
pub(super) const V2_LIST_RESP: &str = r##"{"result":{"structuredContent":{"data":{"memories":[{"memory_id":"m1","fetch":{"tool":"moot_memory_get","arguments":{"memory_id":"m1"}},"subject":"test","provenance":"imported"}],"has_more":false},"surface_version":"v2","tool":"moot_memory_list"},"isError":false}}"##;

pub(super) const V2_GET_RESP: &str = r##"{"result":{"structuredContent":{"data":{"memories":[{"memory_id":"m1","placement":{"wing":"Agentic Memory","room":"harness-import/slug1/MEMORY.md"},"content":"Memory Index content","event_time":"2026-09-09T00:00:00Z","state":"active"}]},"surface_version":"v2","tool":"moot_memory_get"},"isError":false}}"##;

/// The exact ARIA v2 refusal frame for a stale list cursor (HTTP 200, no
/// top-level JSON-RPC error, no `data`).
pub(super) const CURSOR_STALE_FRAME: &str = r##"{"jsonrpc":"2.0","id":1,"result":{"isError":true,"content":[{"type":"text","text":"The inventory changed; restart moot_memory_list without the cursor."}],"structuredContent":{"surface_version":"v2","tool":"moot_memory_list","error":{"code":"cursor_stale","message":"The inventory changed; restart moot_memory_list without the cursor.","retryable":true},"meta":{}}}}"##;

/// ARIA v2 refusal for an unknown or superseded memory id.
pub(super) const MEMORY_NOT_FOUND_FRAME: &str = r##"{"jsonrpc":"2.0","id":1,"result":{"isError":true,"content":[{"type":"text","text":"memory not found"}],"structuredContent":{"surface_version":"v2","tool":"moot_memory_get","error":{"code":"memory_not_found","message":"memory not found","retryable":false},"meta":{}}}}"##;

/// ARIA v2 refusal that is not about the id: the estate itself is unavailable.
pub(super) const ESTATE_UNAVAILABLE_FRAME: &str = r##"{"jsonrpc":"2.0","id":1,"result":{"isError":true,"content":[{"type":"text","text":"estate unavailable"}],"structuredContent":{"surface_version":"v2","tool":"moot_memory_get","error":{"code":"estate_unavailable","message":"estate unavailable","retryable":true},"meta":{}}}}"##;

pub(super) const PAGE1_FIXTURE: &str = include_str!("../../../../../../../distribution/plugin/tests/fixtures/rust_memory_list_page1.json");

pub(super) const PAGE2_FIXTURE: &str = include_str!("../../../../../../../distribution/plugin/tests/fixtures/rust_memory_list_page2.json");

pub(super) const GET_BATCH_FIXTURE: &str = include_str!("../../../../../../../distribution/plugin/tests/fixtures/rust_memory_get_batch.json");

pub(super) const LIST_FIXTURE: &str = include_str!("../../../../../../../distribution/plugin/tests/fixtures/rust_memory_list.json");

pub(super) const GET_FIXTURE: &str = include_str!("../../../../../../../distribution/plugin/tests/fixtures/rust_memory_get.json");

/// Test setup only: the ids a list fixture page carries, in page order.
pub(super) fn fixture_page_ids(fixture: &str) -> Vec<String> {
    let full: Value = serde_json::from_str(fixture).expect("fixture must parse");
    full.pointer("/result/structuredContent/data/memories").and_then(|v| v.as_array())
        .expect("fixture page has memories")
        .iter()
        .map(|m| m["memory_id"].as_str().expect("row has memory_id").to_string())
        .collect()
}

/// Test setup only: `next_cursor` of a list fixture page.
pub(super) fn fixture_next_cursor(fixture: &str) -> String {
    let full: Value = serde_json::from_str(fixture).expect("fixture must parse");
    full.pointer("/result/structuredContent/data/next_cursor").and_then(|v| v.as_str())
        .expect("fixture page has next_cursor").to_string()
}

/// The 207 ids of the two-page fixture run, and the five get bodies that
/// answer them in 50-id chunks. The recorded batch fixture covers exactly the
/// first 50 ids of page 1; the remaining four chunks are synthesized from the
/// page ids (distinct `harness-import/bigslug/synth-<n>.md` rooms) because
/// no recorded batch exists for them.
pub(super) fn two_page_run() -> (Vec<String>, Vec<String>) {
    let mut ids = fixture_page_ids(PAGE1_FIXTURE);
    ids.extend(fixture_page_ids(PAGE2_FIXTURE));
    assert_eq!(ids.len(), 207, "fixture run is 200 + 7 ids");
    let mut bodies = vec![GET_BATCH_FIXTURE.to_string()];
    for (n, chunk) in ids[50..].chunks(50).enumerate() {
        let rooms: Vec<String> = (0..chunk.len())
            .map(|i| format!("harness-import/bigslug/synth-{n}-{i}.md"))
            .collect();
        let records: Vec<(&str, &str, &str, &str)> = chunk.iter().zip(rooms.iter())
            .map(|(id, room)| (id.as_str(), room.as_str(), "synth body\n", "active"))
            .collect();
        bodies.push(get_body(&records));
    }
    (ids, bodies)
}

pub(super) fn write_memory(claude_dir: &Path, slug: &str, files: &[(&str, &str)]) {
    let memory_dir = project_memory_dir(claude_dir, slug);
    fs::create_dir_all(&memory_dir).unwrap();
    for (name, body) in files {
        fs::write(memory_dir.join(name), body).unwrap();
    }
}

pub(super) fn sweep_fixture(claude_dir: &Path) {
    write_memory(claude_dir, "a-proj", &[("x.md", "x\n")]);
    write_memory(claude_dir, "b-proj", &[("y.md", "y\n"), (".hidden", "h\n")]);
}

pub(super) fn run_sweep(claude_dir: &Path, responses: Vec<(u16, &str)>, input: &str) -> String {
    let daemon = MockDaemon::alive(responses);
    let mut out = Vec::new();
    run_ingest_sweep(&daemon, 4242, claude_dir, false, &mut input.as_bytes(), &mut out);
    String::from_utf8(out).unwrap()
}

pub(super) fn settings_backups(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.file_name().unwrap().to_string_lossy().contains(".mootx01-bak-"))
        .collect()
}

pub(super) fn run_enable_at(home: &Path, yes: bool, daemon: &MockDaemon, input: &str) -> (Result<(), EnableFailure>, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let result = enable(home, yes, false, daemon, &mut input.as_bytes(), &mut out, &mut err);
    (result, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

pub(super) const SWIFT_SUMMARY_FOR_H_HOOK: &str = concat!(
    "\n",
    "Harness Memory Mode will make these changes:\n",
    "\n",
    "  1. ~/.claude/settings.json  — set \"autoMemoryEnabled\": false\n",
    "                              — add a PreToolUse hook entry\n",
    "     (backup written before edit)\n",
    "  2. /h/hook.sh\n",
    "     installed, made executable\n",
    "  3. ~/.claude/CLAUDE.md  — append memory-governance block\n",
    "     (created if absent)\n",
    "\n",
    "Project memory writes will be intercepted and filed in the MOOTx01 estate.\n",
    "Disable with `mootx01 disable harness-memory` to reverse all changes.\n",
    "\n",
);

pub(super) fn files_under(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect()
}

pub(super) const NO_PROJECTS: &str = "No existing project memories found — nothing to ingest.\n";

pub(super) fn step_lines(settings_line: &str, hook_path: &Path) -> String {
    format!(
        "{settings_line}  ✓ hook installed: {}\n  ✓ memory-governance block merged into ~/.claude/CLAUDE.md\n  ✓ Harness Memory Mode enabled\n\n",
        hook_path.display()
    )
}

pub(super) const OLD_BYTES: &[u8] = b"{\"theme\": \"dark\"}";
