// codechi:test zit
//! mirror_confirmation.rs — the B-6 write-confirmation step, wired through the server
//! (write-confirmation gates G1-G5, defined below).
//!
//! Each confirmation test sends one client `tools/call` through `BridgeServer::handle_message`,
//! against two stub backends. The primary, which the client drives, answers the write
//! with a fixed reply. The secondary answers the mirrored write with a scripted reply.
//! The test then reads the bridge's own stats snapshot:
//!
//!   - `secondary_failure_count` counts each mirror the bridge refuses.
//!   - the `<secondary>.tools/call.mirror` latency series gets one sample for each
//!     mirror the bridge accepts.
//!
//! The stubs log every line they receive, so each confirmation test also checks that the mirrored
//! write reached the secondary under the secondary's own tool name, carrying the
//! client's content. Without that check, a refusal test could pass because no mirror
//! was sent at all.
//!
//! G5 is asserted in every confirmation test: the line `handle_message` returns is the primary's
//! reply, byte for byte. The primary reply has spaces after its colons and commas, so
//! a bridge that re-serialized the reply would change its bytes and fail here.
//!
//! The gates, as SPEC § 5 B-6 defines the confirmation each one exercises:
//!   - G1 and G2: a mootText secondary. G1 is a `filed memory <UUID>` reply, which
//!     confirms the mirror. G2 is other text, or no text item, which fails it.
//!   - G3: a jsonObjects secondary with `idKey` set. The reply confirms only when it
//!     is a JSON object holding a non-empty string under `idKey`.
//!   - G4: a jsonObjects secondary with no `idKey`. Any JSON object confirms by parsing
//!     alone.
//!   - G5: the client receives the primary's reply byte for byte (SPEC I-4, I-6).
//!
//! The `_fails` tests assert that the bridge refuses the mirror, so they fail while
//! the bridge still accepts it. The `_confirms` tests pass either way.
//!
//! The stubs are `/usr/bin/awk` scripts in a scratch directory whose name has a space, and
//! every launch path is double-quoted.

use crate::scratch::ScratchDir;
use crate::stub_program::LOG_ENV_VAR;
use crate::stub_rig::handshake;
use moot_bridge::backend::RawMcpBackend;
use moot_bridge::bridge::{BridgeBackend, BridgeServer};
use moot_bridge::config::VerbMap;
use moot_bridge::stats::BridgeStatsSnapshot;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;
use std::sync::mpsc;

struct BackendCleanup(Option<String>);

impl Drop for BackendCleanup {
    fn drop(&mut self) {
        if let Some(pid) = &self.0 {
            let _ = Command::new("/bin/kill").args(["-KILL", pid]).output();
        }
    }
}

/// The env var carrying the path of the file that holds the one reply line a stub sends.
const REPLY_ENV_VAR: &str = "MOOT_BRIDGE_STUB_REPLY";

/// The content the client writes in every test.
const CLIENT_CONTENT: &str = "remember this";

/// The primary's reply to the client's write. The spaces after colons and commas are
/// deliberate: the bridge must relay this line byte for byte (G5).
const PRIMARY_REPLY: &str = r#"{"jsonrpc": "2.0", "id": 7, "result": {"content": [{"type": "text", "text": "stored in the primary"}], "isError": false}}"#;

/// The stub backend. It logs every line it receives to `$MOOT_BRIDGE_STUB_LOG`, then
/// answers `initialize` with a result, answers any other line that has a numeric id
/// with the one reply line read from `$MOOT_BRIDGE_STUB_REPLY`, and answers nothing
/// for a notification.
///
/// The reply file is read once, in BEGIN, so every reply is exactly that file's line.
/// `fflush()` after every write is load-bearing: without it awk block-buffers into the
/// pipe and the bridge waits forever for a reply that was written but not flushed.
const SCRIPTED_STUB: &str = r##"
BEGIN {
    reply_path = ENVIRON["MOOT_BRIDGE_STUB_REPLY"]
    getline scripted < reply_path
    close(reply_path)
}
{
    log_path = ENVIRON["MOOT_BRIDGE_STUB_LOG"]
    print $0 >> log_path
    close(log_path)
    if (index($0, "\"method\":\"initialize\"") > 0) {
        printf "{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"tools\":[],\"echo\":0}}\n"
    } else if (match($0, /"id"[ ]*:[ ]*[0-9]+/)) {
        print scripted
    }
    fflush()
}
"##;

/// One backend of a scenario.
struct Side {
    /// The backend's name in the config. It also prefixes its latency labels.
    name: &'static str,
    /// The tool the client calls to write through this backend when it is primary. The
    /// bridge calls the same name, through the primary's verbMap, to classify the write.
    write: &'static str,
    /// The backend's verbMap as config JSON, `resultFormat` included.
    verb_map: Value,
}

/// mootx01: writes through `moot_file_memory`, and its write replies are mootText.
fn mootx01() -> Side {
    Side {
        name: "mootx01",
        write: "moot_file_memory",
        verb_map: json!({
            "write": "moot_file_memory",
            "query": "moot_recall",
            "contentArg": "content",
            "queryArg": "query",
            "constantArgs": { "location": "mirror" },
            "subjectArg": "subject",
            "resultFormat": { "kind": "mootText" }
        }),
    }
}

/// MemPalace: writes through `mempalace_add_drawer`, and its write replies are one JSON
/// object inside a text item. `id_key` is the config's `idKey`, or `None` when the
/// config has none.
fn mempalace(id_key: Option<&str>) -> Side {
    let mut result_format = json!({ "kind": "jsonObjects", "contentKey": "text" });
    if let Some(key) = id_key {
        result_format["idKey"] = json!(key);
    }
    Side {
        name: "mempalace",
        write: "mempalace_add_drawer",
        verb_map: json!({
            "write": "mempalace_add_drawer",
            "query": "mempalace_search",
            "contentArg": "content",
            "queryArg": "query",
            "constantArgs": { "wing": "bridge", "room": "mirror" },
            "resultFormat": result_format
        }),
    }
}

/// What one client write produced, as the bridge and its stubs saw it.
struct Outcome {
    /// The line `handle_message` returned for the client's write.
    client_reply: Option<String>,
    /// The client line the bridge was given, as sent.
    client_line: String,
    /// Lines the primary received after its handshake.
    primary_received: Vec<String>,
    /// Lines the secondary received after its handshake. This is the mirrored write,
    /// when one was sent.
    secondary_received: Vec<String>,
    /// The bridge's stats snapshot, taken right after the write was handled.
    stats: BridgeStatsSnapshot,
    /// The secondary's name, which names its mirror latency series.
    secondary_name: &'static str,
}

/// Drives one client write through a bridge whose primary is `primary` and whose
/// secondary is `secondary`. The secondary answers the mirrored write with
/// `secondary_reply`, and the primary answers the client with `PRIMARY_REPLY`.
fn mirrored_write(label: &str, primary: Side, secondary: Side, secondary_reply: &Value) -> Outcome {
    // The directory name has a space on purpose. The launch commands quote their paths
    // (see `stub_command`), so a launch that splits on whitespace fails here.
    let dir = ScratchDir::new(&format!(
        "moot bridge mirror-confirmation {} {}",
        std::process::id(),
        label
    ));
    let script = dir.write("stub.awk", SCRIPTED_STUB);
    let primary_log = dir.write("primary.log", "");
    let secondary_log = dir.write("secondary.log", "");
    let primary_reply_file = dir.write("primary-reply.json", &format!("{PRIMARY_REPLY}\n"));
    let secondary_reply_file = dir.write("secondary-reply.json", &format!("{secondary_reply}\n"));

    let mut primary_transport = start_stub(
        primary.name,
        &stub_command(&primary_log, &primary_reply_file, &script),
    );
    let mut secondary_transport = start_stub(
        secondary.name,
        &stub_command(&secondary_log, &secondary_reply_file, &script),
    );
    handshake(&mut primary_transport);
    handshake(&mut secondary_transport);

    let mut server = BridgeServer::new(
        vec![
            BridgeBackend {
                transport: primary_transport,
                name: primary.name.to_string(),
                verb_map: verb_map_of(&primary),
            },
            BridgeBackend {
                transport: secondary_transport,
                name: secondary.name.to_string(),
                verb_map: verb_map_of(&secondary),
            },
        ],
        0,
    );

    let client_line = json!({
        "jsonrpc": "2.0",
        "id": 7,
        "method": "tools/call",
        "params": { "name": primary.write, "arguments": { "content": CLIENT_CONTENT } }
    })
    .to_string();
    let client_reply = server.handle_message(&client_line);
    let stats = server.stats().snapshot();
    // Dropping the server drops both transports, and each transport stops its stub.
    drop(server);

    Outcome {
        client_reply,
        client_line,
        primary_received: received_after_handshake(&primary_log),
        secondary_received: received_after_handshake(&secondary_log),
        stats,
        secondary_name: secondary.name,
    }
}

/// Launches one stub backend from its command string.
fn start_stub(name: &str, command: &str) -> RawMcpBackend {
    RawMcpBackend::start(name, command).expect("stub backend starts")
}

/// The launch command for one stub: its log and reply paths as env-var prefixes, then
/// `awk -f <script>`. Each path is double-quoted, so a path with a space stays one
/// argument.
fn stub_command(log: &Path, reply: &Path, script: &Path) -> String {
    format!(
        "{}=\"{}\" {}=\"{}\" /usr/bin/awk -f \"{}\"",
        LOG_ENV_VAR,
        log.display(),
        REPLY_ENV_VAR,
        reply.display(),
        script.display()
    )
}

/// Decodes a side's verbMap with the same parser the config loader uses.
fn verb_map_of(side: &Side) -> VerbMap {
    serde_json::from_value(side.verb_map.clone()).expect("verbMap decodes")
}

/// The lines a stub logged after its handshake line, in order.
fn received_after_handshake(log: &Path) -> Vec<String> {
    let mut lines: Vec<String> = std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect();
    assert!(!lines.is_empty(), "stub log must hold the handshake");
    let first = lines.remove(0);
    assert!(
        first.contains("\"method\":\"initialize\""),
        "first logged line must be the handshake: {first}"
    );
    lines
}

/// A full JSON-RPC reply object whose `result.content` is `content`.
fn reply_with_content(content: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": 1, "result": { "content": content } })
}

/// A full JSON-RPC reply object carrying one text item.
fn text_reply(text: &str) -> Value {
    reply_with_content(json!([{ "type": "text", "text": text }]))
}

/// Asserts the mirror was sent: the client's write reached the primary verbatim, and
/// exactly one mirrored write reached the secondary, under `expected_tool`, carrying the
/// client's content. This holds whatever the secondary replied. It proves a mirror went
/// out, so a refusal test cannot pass because nothing was sent.
fn assert_mirror_sent(o: &Outcome, expected_tool: &str) {
    assert_eq!(
        o.primary_received,
        vec![o.client_line.clone()],
        "the client's write must reach the primary verbatim"
    );
    assert_eq!(
        o.secondary_received.len(),
        1,
        "exactly one mirrored write must reach the secondary: {:?}",
        o.secondary_received
    );
    let mirrored: Value =
        serde_json::from_str(&o.secondary_received[0]).expect("mirrored write is JSON");
    assert_eq!(mirrored["method"].as_str(), Some("tools/call"));
    assert_eq!(
        mirrored["params"]["name"].as_str(),
        Some(expected_tool),
        "the mirror must use the secondary's write tool"
    );
    assert_eq!(
        mirrored["params"]["arguments"]["content"].as_str(),
        Some(CLIENT_CONTENT),
        "the mirror must carry the client's content"
    );
}

/// G5: the line `handle_message` returned is the primary's reply, byte for byte.
fn assert_client_reply_is_primary_reply(o: &Outcome) {
    assert_eq!(
        o.client_reply.as_deref(),
        Some(PRIMARY_REPLY),
        "G5: the client line must be the primary's reply, byte for byte"
    );
}

/// Mirror latency samples recorded for the secondary. Zero when the series does not exist.
fn mirror_samples(o: &Outcome) -> usize {
    let label = format!("{}.tools/call.mirror", o.secondary_name);
    o.stats
        .series
        .iter()
        .find(|s| s.label == label)
        .map_or(0, |s| s.total_count)
}

/// A confirmed mirror: no secondary failure, and one mirror latency sample.
fn assert_confirmed(o: &Outcome) {
    assert_eq!(
        o.stats.secondary_failure_count, 0,
        "a confirmed mirror is not a secondary failure"
    );
    assert_eq!(
        mirror_samples(o),
        1,
        "a confirmed mirror records one `{}.tools/call.mirror` sample",
        o.secondary_name
    );
}

/// A refused mirror: one secondary failure, and no mirror latency sample.
fn assert_refused(o: &Outcome) {
    assert_eq!(
        o.stats.secondary_failure_count, 1,
        "a refused mirror counts one secondary failure"
    );
    assert_eq!(
        mirror_samples(o),
        0,
        "a refused mirror records no `{}.tools/call.mirror` sample",
        o.secondary_name
    );
}

#[test]
fn stop_kills_and_reaps_a_backend_that_ignores_sigterm() {
    let dir = ScratchDir::new(&format!("moot bridge stop {}", std::process::id()));
    let script = dir.write("ignore-term.sh", "trap '' TERM\necho $$\nexec sleep 120\n");
    let mut backend = start_stub("stubborn", &format!("/bin/sh \"{}\"", script.display()));
    let pid = backend.send_and_receive("probe").expect("stub reports its pid");
    let mut cleanup = BackendCleanup(Some(pid.clone()));
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        backend.stop();
        let _ = tx.send(backend);
    });
    let mut backend = rx.recv_timeout(crate::child_wait::CHILD_EXIT_BOUND)
        .expect("stop must kill and reap the backend before the deadline");
    let probe = Command::new("/bin/kill").args(["-0", &pid]).output().expect("probe backend pid");
    assert!(!probe.status.success(), "backend still exists after stop");
    assert!(String::from_utf8_lossy(&probe.stderr).contains("No such process"), "{:?}", probe);
    cleanup.0 = None;
    backend.stop();
}

#[test]
fn swapped_session_splices_tools_reports_status_and_mirrors_back() {
    let dir = ScratchDir::new(&format!("moot bridge swapped session {}", std::process::id()));
    let script = dir.write("stub.awk", r##"
BEGIN {
    reply_path = ENVIRON["MOOT_BRIDGE_STUB_REPLY"]
    getline scripted < reply_path
    close(reply_path)
}
{
    log_path = ENVIRON["MOOT_BRIDGE_STUB_LOG"]
    print $0 >> log_path
    close(log_path)
    if (index($0, "\"method\":\"initialize\"") > 0) {
        print "{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{}}"
    } else if (index($0, "\"method\":\"tools/list\"") > 0) {
        print "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"tools\":[{\"name\":\"moot_file_memory\"},{\"name\":\"moot_recall\"}]}}"
    } else if (match($0, /"id"[ ]*:[ ]*[0-9]+/)) {
        print scripted
    }
    fflush()
}
"##);
    let moot_log = dir.write("moot.log", "");
    let palace_log = dir.write("palace.log", "");
    let moot_reply = dir.write("moot-reply.json", &format!("{}\n", text_reply("filed memory 0f8fad5b-d9cb-469f-a165-70867728950e")));
    let palace_reply = dir.write("palace-reply.json", &format!("{PRIMARY_REPLY}\n"));
    let moot = mootx01();
    let palace = mempalace(Some("drawer_id"));
    let mut moot_transport = start_stub(moot.name, &stub_command(&moot_log, &moot_reply, &script));
    let mut palace_transport = start_stub(palace.name, &stub_command(&palace_log, &palace_reply, &script));
    handshake(&mut moot_transport);
    handshake(&mut palace_transport);
    let mut server = BridgeServer::new(vec![
        BridgeBackend { transport: moot_transport, name: moot.name.to_string(), verb_map: verb_map_of(&moot) },
        BridgeBackend { transport: palace_transport, name: palace.name.to_string(), verb_map: verb_map_of(&palace) },
    ], 0);

    let list = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }).to_string();
    let reply: Value = serde_json::from_str(&server.handle_message(&list).unwrap()).unwrap();
    let tools = reply["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|tool| tool["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["moot_file_memory", "moot_recall", "bridge_set_primary", "bridge_status"]);

    let call = |id, name, arguments| json!({
        "jsonrpc": "2.0", "id": id, "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    }).to_string();
    let swapped: Value = serde_json::from_str(&server.handle_message(&call(2, "bridge_set_primary", json!({ "backend": "mempalace" }))).unwrap()).unwrap();
    assert_eq!(swapped["result"]["isError"], false);
    assert!(swapped["result"]["content"][0]["text"].as_str().unwrap().contains("primary is now \"mempalace\" (was \"mootx01\")"));
    let unknown: Value = serde_json::from_str(&server.handle_message(&call(3, "bridge_set_primary", json!({ "backend": "unknown" }))).unwrap()).unwrap();
    assert_eq!(unknown["result"]["isError"], true);
    assert!(unknown["result"]["content"][0]["text"].as_str().unwrap().contains("unknown backend \"unknown\""));
    let missing: Value = serde_json::from_str(&server.handle_message(&call(4, "bridge_set_primary", json!({}))).unwrap()).unwrap();
    assert_eq!(missing["result"]["isError"], true);
    assert_eq!(missing["result"]["content"][0]["text"], "bridge_set_primary requires a `backend` string argument");

    let write = call(7, palace.write, json!({ "content": CLIENT_CONTENT }));
    assert_eq!(server.handle_message(&write).as_deref(), Some(PRIMARY_REPLY));
    let status: Value = serde_json::from_str(&server.handle_message(&call(8, "bridge_status", json!({}))).unwrap()).unwrap();
    assert_eq!(status["result"]["isError"], false);
    let text = status["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("primary:   mempalace"), "{text}");
    assert!(text.contains("secondary: mootx01"), "{text}");
    assert!(text.contains("backends:  mootx01, mempalace"), "{text}");
    assert!(text.lines().any(|line| line.contains("mootx01.tools/call.mirror:") && line.ends_with("n=1")), "{text}");
    assert!(text.contains("secondary write failures (non-fatal): 0"), "{text}");
    drop(server);
    assert_eq!(received_after_handshake(&palace_log), vec![write]);
    let moot_lines = received_after_handshake(&moot_log);
    assert_eq!(moot_lines.len(), 2);
    assert_eq!(moot_lines[0], list);
    let mirrored: Value = serde_json::from_str(&moot_lines[1]).unwrap();
    assert_eq!(mirrored["method"], "tools/call");
    assert_eq!(mirrored["params"]["name"], moot.write);
    assert_eq!(mirrored["params"]["arguments"]["content"], CLIENT_CONTENT);
}

// MARK: - mootText secondary (mootx01): G1, G2
//
// The primary is MemPalace, so the client writes with `mempalace_add_drawer`. The
// bridge mirrors to mootx01 as `moot_file_memory`.

/// G1: a mootText secondary replies `filed memory <UUID>`. The mirror is confirmed.
#[test]
fn g1_moot_text_filed_memory_confirms() {
    let reply = text_reply("filed memory 0f8fad5b-d9cb-469f-a165-70867728950e");
    let o = mirrored_write(
        "g1_moot_text_filed_memory_confirms",
        mempalace(Some("drawer_id")),
        mootx01(),
        &reply,
    );
    assert_mirror_sent(&o, "moot_file_memory");
    assert_client_reply_is_primary_reply(&o);
    assert_confirmed(&o);
}

/// G2: a mootText secondary replies with text that is not `filed memory <UUID>`. The
/// mirror is refused.
#[test]
fn g2_moot_text_other_text_fails() {
    let reply = text_reply("subject is required");
    let o = mirrored_write(
        "g2_moot_text_other_text_fails",
        mempalace(Some("drawer_id")),
        mootx01(),
        &reply,
    );
    assert_mirror_sent(&o, "moot_file_memory");
    assert_client_reply_is_primary_reply(&o);
    assert_refused(&o);
}

/// G2: a mootText secondary replies with no text item, here an image alone. The mirror
/// is refused.
#[test]
fn g2_moot_text_no_text_item_fails() {
    let reply = reply_with_content(json!([{ "type": "image", "data": "x" }]));
    let o = mirrored_write(
        "g2_moot_text_no_text_item_fails",
        mempalace(Some("drawer_id")),
        mootx01(),
        &reply,
    );
    assert_mirror_sent(&o, "moot_file_memory");
    assert_client_reply_is_primary_reply(&o);
    assert_refused(&o);
}

// MARK: - jsonObjects secondary (MemPalace): G3, G4
//
// The primary is mootx01, so the client writes with `moot_file_memory`. The bridge
// mirrors to MemPalace as `mempalace_add_drawer`.

/// G3: a jsonObjects secondary with `idKey` replies with a `drawer_id`. The mirror is
/// confirmed.
#[test]
fn g3_json_objects_id_key_success_confirms() {
    let reply = text_reply(r#"{"success":true,"drawer_id":"x"}"#);
    let o = mirrored_write(
        "g3_json_objects_id_key_success_confirms",
        mootx01(),
        mempalace(Some("drawer_id")),
        &reply,
    );
    assert_mirror_sent(&o, "mempalace_add_drawer");
    assert_client_reply_is_primary_reply(&o);
    assert_confirmed(&o);
}

/// G3: a failure object with no `drawer_id` is a JSON object, but it is refused.
#[test]
fn g3_json_objects_success_false_fails() {
    let reply = text_reply(r#"{"success":false,"error":"e"}"#);
    let o = mirrored_write(
        "g3_json_objects_success_false_fails",
        mootx01(),
        mempalace(Some("drawer_id")),
        &reply,
    );
    assert_mirror_sent(&o, "mempalace_add_drawer");
    assert_client_reply_is_primary_reply(&o);
    assert_refused(&o);
}

/// G3: MemPalace's "no palace" failure carries no `drawer_id`. The mirror is refused.
#[test]
fn g3_json_objects_no_palace_fails() {
    let reply = text_reply(r#"{"error":"No palace found"}"#);
    let o = mirrored_write(
        "g3_json_objects_no_palace_fails",
        mootx01(),
        mempalace(Some("drawer_id")),
        &reply,
    );
    assert_mirror_sent(&o, "mempalace_add_drawer");
    assert_client_reply_is_primary_reply(&o);
    assert_refused(&o);
}

/// G3: text that does not parse as JSON is refused.
#[test]
fn g3_json_objects_non_json_fails() {
    let reply = text_reply("not json");
    let o = mirrored_write(
        "g3_json_objects_non_json_fails",
        mootx01(),
        mempalace(Some("drawer_id")),
        &reply,
    );
    assert_mirror_sent(&o, "mempalace_add_drawer");
    assert_client_reply_is_primary_reply(&o);
    assert_refused(&o);
}

/// G4: a jsonObjects secondary with no `idKey` confirms any JSON object by parsing alone.
#[test]
fn g4_json_objects_without_id_key_confirms() {
    let reply = text_reply(r#"{"anything":1}"#);
    let o = mirrored_write(
        "g4_json_objects_without_id_key_confirms",
        mootx01(),
        mempalace(None),
        &reply,
    );
    assert_mirror_sent(&o, "mempalace_add_drawer");
    assert_client_reply_is_primary_reply(&o);
    assert_confirmed(&o);
}
