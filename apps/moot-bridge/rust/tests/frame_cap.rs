// codechi:test zit
//! frame_cap.rs — the byte caps on what the bridge reads: a client frame at most 4 MiB
//! (4194304 bytes), a backend reply at most 16 MiB (16777216 bytes). Both are counted as the
//! line's bytes before its `\n`.
//!
//! Boundary payloads use literal byte counts; a separate test checks the crate's named caps
//! against those fixed values.
//!
//! Each cap is tested at its boundary and one byte over:
//!
//!   - client frames: a frame of cap-1 and of cap is forwarded to the primary and answered.
//!     A frame of cap+1 is refused with a parseError (-32700, id null), reaches no backend,
//!     and the next request on the same session is answered normally. A regression that
//!     forwards the over-cap frame shows up as a reply carrying the frame's own id.
//!   - backend replies: a reply of cap-1 and of cap is relayed to the client with its length and
//!     its id intact. A reply of cap+1 to a relayed request is answered with -32603 carrying that
//!     request's id, and the next exchange with the same backend reads that backend's own reply.
//!     A regression that relays the over-cap reply shows up as a 16 MiB line in place of the error.
//!   - the secondary and the startup handshake: a mirrored write whose secondary reply is over
//!     the cap is one secondary failure, and the client's reply is the primary's. An initialize
//!     reply over the cap fails the start with the exact text.
//!
//! The stubs are awk programs (see STUB_PROGRAM). A stub logs the LENGTH of every line it
//! receives, not the line, so a 4 MiB frame is never written to a log. A stub sends an
//! over-cap reply by printing a short prefix, then `head -c` and `tr` build the padding, then
//! it prints the suffix. The padding never exists as an awk string.
//!
//! Most tests run in-process: `run_bridge` over a Cursor, or `BridgeServer::handle_message`
//! for the mirror. The regular-file stdin test runs the binary with a bounded child wait.
//! A stub logs each line before it replies, so a reply the bridge has read always has its
//! request in the log.

#[cfg(unix)]
use crate::child_wait::{ChildWait, CHILD_EXIT_BOUND};
#[cfg(unix)]
use crate::scratch::ScratchDir;
#[cfg(unix)]
use crate::stub_program::LOG_ENV_VAR;
#[cfg(unix)]
use crate::stub_rig::{backend_entry, handshake, handshake_line};
#[cfg(unix)]
use moot_bridge::backend::RawMcpBackend;
#[cfg(unix)]
use moot_bridge::bridge::{BridgeBackend, BridgeServer};
#[cfg(unix)]
use moot_bridge::config::{BridgeConfig, VerbMap};
#[cfg(unix)]
use moot_bridge::{run_bridge, BridgeError};
#[cfg(unix)]
use serde_json::{json, Value};
#[cfg(unix)]
use std::io::{BufReader, Cursor};
#[cfg(unix)]
use std::path::{Path, PathBuf};

/// The client frame cap, in bytes: 4 MiB, the line's bytes before its newline.
#[cfg(unix)]
const FRAME_CAP: usize = 4_194_304;
/// The backend reply cap, in bytes: 16 MiB, counted the same way.
#[cfg(unix)]
const REPLY_CAP: usize = 16_777_216;

/// Both public caps carry the fixed byte values used by these boundary tests.
#[test]
fn caps_are_named_constants() {
    assert_eq!(moot_bridge::CLIENT_FRAME_MAX_BYTES, 4_194_304);
    assert_eq!(moot_bridge::BACKEND_REPLY_MAX_BYTES, 16_777_216);
}

/// The stub backend.
///
/// Every line it receives is logged as its LENGTH to `$MOOT_BRIDGE_STUB_LOG`. The log file
/// is closed before any reply is written, so a reply the bridge has read implies the line that
/// produced it is already in the log.
///
/// A line with an id, numeric or string, gets a result that echoes the id, unless it contains
/// `$MOOT_BRIDGE_STUB_BIG_WHEN` (and that variable is non-empty). Such a line gets one reply of
/// `$MOOT_BRIDGE_STUB_BIG_BYTES` bytes, newline excluded: the envelope around
/// `$MOOT_BRIDGE_STUB_BIG_TEXT`, then padding. The padding is written by `head -c` reading
/// /dev/zero through `tr`, so awk never holds it.
///
/// A line with a method and no id is a notification and gets no reply.
///
/// `fflush()` runs before the `system()` call that writes the padding. Without it, awk's buffered
/// prefix would reach the pipe after the padding and the reply would be out of order.
#[cfg(unix)]
const STUB_PROGRAM: &str = r#"
BEGIN {
    log_path = ENVIRON["MOOT_BRIDGE_STUB_LOG"]
    big_when = ENVIRON["MOOT_BRIDGE_STUB_BIG_WHEN"]
    big_bytes = ENVIRON["MOOT_BRIDGE_STUB_BIG_BYTES"] + 0
    big_text = ENVIRON["MOOT_BRIDGE_STUB_BIG_TEXT"]
}
{
    print length($0) >> log_path
    close(log_path)
    if (match($0, /"id"[ ]*:[ ]*("[^"]*"|[0-9]+)/)) {
        # The id parse stops at a string id's closing quote, or at the first non-digit of a
        # numeric id.
        id_text = substr($0, RSTART, RLENGTH)
        sub(/^"id"[ ]*:[ ]*/, "", id_text)
        if (big_when != "" && index($0, big_when) > 0) {
            before = "{\"jsonrpc\":\"2.0\",\"id\":" id_text ",\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"" big_text
            after = "\"}],\"isError\":false}}"
            printf "%s", before
            fflush()
            system("head -c " (big_bytes - length(before) - length(after)) " /dev/zero | tr '\\0' a")
            printf "%s\n", after
        } else {
            printf "{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{\"tools\":[],\"echo\":%s}}\n", id_text, id_text
        }
    } else if (index($0, "\"method\"") > 0) {
        # A notification: no reply.
    } else {
        printf "{\"jsonrpc\":\"2.0\",\"id\":null,\"error\":{\"code\":-32700,\"message\":\"stub backend: parse error\"}}\n"
    }
    fflush()
}
"#;

/// The substring of the `r1` request line. The stub answers that request oversized.
#[cfg(unix)]
const R1_WHEN: &str = "\"id\":\"r1\"";
/// The substring of the startup initialize line.
#[cfg(unix)]
const INITIALIZE_WHEN: &str = "\"method\":\"initialize\"";
/// The substring of a mirrored write, which the bridge sends as a `tools/call`.
#[cfg(unix)]
const MIRROR_WHEN: &str = "\"method\":\"tools/call\"";

/// One oversized reply that a stub sends for a request line containing `when`. The reply line
/// is `bytes` long, newline excluded, and begins with the JSON-RPC envelope around `text`.
#[cfg(unix)]
struct BigReply {
    when: &'static str,
    bytes: usize,
    text: &'static str,
}

/// Builds the exact string-id reply bytes emitted by `STUB_PROGRAM`, without the final LF.
/// The prefix, 'a' padding, and suffix preserve every byte, not just the length and id.
#[cfg(unix)]
fn big_reply_bytes(id: &str, reply: &BigReply) -> Vec<u8> {
    let before = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":\"{id}\",\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"{}",
        reply.text
    );
    let after = b"\"}],\"isError\":false}}";
    let mut expected = before.into_bytes();
    expected.resize(reply.bytes - after.len(), b'a');
    expected.extend_from_slice(after);
    expected
}

/// The launch command for one stub. Every path is double-quoted, so the scratch directory's
/// space stays inside one argument. The `NAME=value` words configure the stub: the bridge's
/// command parser passes them to the child as its environment. The values are single-quoted,
/// which keeps the JSON quotes in `when` and the spaces in `text` literal.
#[cfg(unix)]
fn stub_command(script: &Path, log: &Path, big: Option<&BigReply>) -> String {
    let (when, bytes, text) = match big {
        Some(reply) => (reply.when, reply.bytes, reply.text),
        None => ("", 0, ""),
    };
    let log = log.display();
    let script = script.display();
    format!(
        "{LOG_ENV_VAR}=\"{log}\" MOOT_BRIDGE_STUB_BIG_WHEN='{when}' \
         MOOT_BRIDGE_STUB_BIG_BYTES={bytes} MOOT_BRIDGE_STUB_BIG_TEXT='{text}' \
         /usr/bin/awk -f \"{script}\""
    )
}

/// The lengths of the lines a stub logged, in order, after its startup handshake. Asserts that
/// the first logged line is that handshake, so every length returned is a client line.
#[cfg(unix)]
fn client_lengths(log: &Path) -> Vec<usize> {
    let mut lengths: Vec<usize> = std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(|line| line.parse().expect("the stub logs decimal lengths"))
        .collect();
    assert!(!lengths.is_empty(), "the stub logged no handshake");
    assert_eq!(
        lengths.remove(0),
        handshake_line().len(),
        "the first line a backend receives is the startup handshake"
    );
    lengths
}

/// What one `run_bridge` call produced: its return value and the raw bytes it wrote to the
/// client. The bytes stay raw because one reply in these tests is 16 MiB long.
#[cfg(unix)]
struct Session {
    result: Result<(), BridgeError>,
    out: Vec<u8>,
}

/// The client's output, one entry per newline-terminated line, as text.
#[cfg(unix)]
fn client_lines(out: &[u8]) -> Vec<&str> {
    out.split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| std::str::from_utf8(line).expect("the bridge writes UTF-8 lines"))
        .collect()
}

/// Parses one short client line. The first 120 characters are shown if it is not JSON.
#[cfg(unix)]
fn parse_reply(line: &str) -> Value {
    serde_json::from_str(line).unwrap_or_else(|e| {
        let head: String = line.chars().take(120).collect();
        panic!("client line is not JSON ({e}): {head}")
    })
}

/// A `tools/call` for a tool the bridge does not classify, so it goes to the primary and the
/// primary's reply is relayed. Its `content` argument is padded with 'a' bytes so the whole
/// line is `total` bytes, newline excluded. The padding holds no `"id"`, so the stub's id parse
/// finds only the envelope's id.
#[cfg(unix)]
fn padded_call(id: &str, total: usize) -> String {
    let before = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":\"{id}\",\"method\":\"tools/call\",\"params\":{{\"name\":\"probe\",\"arguments\":{{\"content\":\""
    );
    let after = "\"}}}";
    let padding = total - before.len() - after.len();
    format!("{before}{}{after}", "a".repeat(padding))
}

/// A small `tools/call` with the given string id, relayed the same way as `padded_call`.
#[cfg(unix)]
fn small_call(id: &str) -> String {
    json!({
        "jsonrpc": "2.0", "id": id, "method": "tools/call",
        "params": { "name": "probe", "arguments": {} }
    })
    .to_string()
}

/// Decodes a verbMap with the same parser the config loader uses.
#[cfg(unix)]
fn verb_map(value: Value) -> VerbMap {
    serde_json::from_value(value).expect("verbMap decodes")
}

/// Starts one stub for a `BridgeServer` and performs the startup handshake, as `run_bridge`
/// does for each backend.
#[cfg(unix)]
fn start_backend(name: &str, command: &str) -> RawMcpBackend {
    let mut transport = RawMcpBackend::start(name, command).expect("stub backend starts");
    handshake(&mut transport);
    transport
}

/// One test's scratch directory, its stub script, and the logs of its two stubs. The primary
/// is `stubA`.
#[cfg(unix)]
struct Rig {
    _dir: ScratchDir,
    script: PathBuf,
    log_a: PathBuf,
    log_b: PathBuf,
}

#[cfg(unix)]
impl Rig {
    fn new(label: &str) -> Rig {
        // The directory name has a space on purpose: the launch commands quote their paths.
        let dir = ScratchDir::new(&format!("moot bridge frame-cap {} {label}", std::process::id()));
        let script = dir.write("stub.awk", STUB_PROGRAM);
        let log_a = dir.write("backendA.log", "");
        let log_b = dir.write("backendB.log", "");
        Rig {
            _dir: dir,
            script,
            log_a,
            log_b,
        }
    }

    /// Runs `run_bridge` over `input`. `big_a` and `big_b`, when given, make that backend
    /// answer the matching request with an oversized reply.
    fn run(&self, big_a: Option<&BigReply>, big_b: Option<&BigReply>, input: &[u8]) -> Session {
        let config: BridgeConfig = serde_json::from_value(json!({
            "backendA": backend_entry("stubA", &stub_command(&self.script, &self.log_a, big_a)),
            "backendB": backend_entry("stubB", &stub_command(&self.script, &self.log_b, big_b)),
            "primary": "stubA"
        }))
        .expect("stub config must decode");

        let mut out: Vec<u8> = Vec::new();
        let result = run_bridge(
            &config,
            BufReader::new(Cursor::new(input)),
            &mut out,
            std::io::sink(),
        );
        Session { result, out }
    }
}

// MARK: - Client frames

/// A frame one byte under the cap is forwarded to the primary, and the primary's reply comes back
/// to the client.
///
/// A regression that refuses frames at or below the cap shows up as a parseError here, with no
/// backend line logged.
#[cfg(unix)]
#[test]
fn client_frame_one_byte_under_cap_is_forwarded() {
    let rig = Rig::new("frame-under");
    let frame = padded_call("c1", FRAME_CAP - 1);
    let session = rig.run(None, None, format!("{frame}\n").as_bytes());
    session.result.expect("a frame under the cap must not end the run");

    let lines = client_lines(&session.out);
    assert_eq!(lines.len(), 1, "one reply for the one frame");
    let reply = parse_reply(lines[0]);
    assert_eq!(reply["id"], json!("c1"));
    assert_eq!(
        reply["result"]["echo"],
        json!("c1"),
        "the backend must answer the frame it was sent"
    );
    assert_eq!(
        client_lengths(&rig.log_a),
        vec![FRAME_CAP - 1],
        "the backend must receive the frame, whole"
    );
}

/// A frame of exactly the cap is forwarded to the primary, and the primary's reply comes back to
/// the client.
///
/// A regression that refuses a frame at the cap shows up as a parseError here, with no backend
/// line logged.
#[cfg(unix)]
#[test]
fn client_frame_at_cap_is_forwarded() {
    let rig = Rig::new("frame-at");
    let frame = padded_call("c1", FRAME_CAP);
    let session = rig.run(None, None, format!("{frame}\n").as_bytes());
    session.result.expect("a frame at the cap must not end the run");

    let lines = client_lines(&session.out);
    assert_eq!(lines.len(), 1, "one reply for the one frame");
    let reply = parse_reply(lines[0]);
    assert_eq!(reply["id"], json!("c1"));
    assert_eq!(
        reply["result"]["echo"],
        json!("c1"),
        "the backend must answer the frame it was sent"
    );
    assert_eq!(
        client_lengths(&rig.log_a),
        vec![FRAME_CAP],
        "the backend must receive the frame, whole"
    );
}

/// A frame one byte over the cap is refused: the client gets a parseError (-32700) with a null
/// id and the message `client frame exceeds 4 MiB`, and the backend receives nothing of it. The
/// next request on the same session is answered normally.
///
/// A regression that forwards the over-cap frame shows up as a reply carrying the frame's own
/// id `c1`, and as a backend log entry of the frame's length.
#[cfg(unix)]
#[test]
fn client_frame_over_cap_is_refused_and_session_continues() {
    let rig = Rig::new("frame-over");
    let frame = padded_call("c1", FRAME_CAP + 1);
    let next = small_call("r2");
    let session = rig.run(None, None, format!("{frame}\n{next}\n").as_bytes());
    session.result.expect("the run must continue past a refused frame");

    let lines = client_lines(&session.out);
    assert_eq!(lines.len(), 2, "one refusal, then one reply to the next request");

    let refusal = parse_reply(lines[0]);
    assert_eq!(refusal["error"]["code"], json!(-32700), "the refusal is a parseError");
    assert_eq!(refusal["id"], Value::Null, "a refused frame has no id to echo");
    assert_eq!(
        refusal["error"]["message"],
        json!("client frame exceeds 4 MiB"),
        "the refusal names the cap"
    );

    assert_eq!(
        client_lengths(&rig.log_a),
        vec![next.len()],
        "the refused frame must reach no backend: only the next request is logged"
    );

    let reply = parse_reply(lines[1]);
    assert_eq!(reply["id"], json!("r2"));
    assert_eq!(
        reply["result"]["echo"],
        json!("r2"),
        "the session must answer the next request normally"
    );
}

/// Regular-file stdin refuses an over-cap line and answers the next line in the same session.
/// The binary wraps stdin in a `BufReader`, so a file follows the same bounded-read path as a pipe.
#[cfg(unix)]
#[test]
fn regular_file_client_frame_is_refused_with_bounded_memory_and_session_continues() {
    use std::fs::File;
    use std::process::{Command, Stdio};

    let rig = Rig::new("regular-file-stdin");
    let frame = padded_call("c1", FRAME_CAP + 1);
    let next = small_call("r2");
    let input_path = rig._dir.write("stdin.jsonl", &format!("{frame}\n{next}\n"));
    let config = json!({
        "backendA": backend_entry("stubA", &stub_command(&rig.script, &rig.log_a, None)),
        "backendB": backend_entry("stubB", &stub_command(&rig.script, &rig.log_b, None)),
        "primary": "stubA"
    });
    let config_path = rig._dir.write("config.json", &config.to_string());
    // Pass the file itself as fd 0: writing its contents into a pipe would not test file stdin.
    let mut child = ChildWait::spawn(
        Command::new(env!("CARGO_BIN_EXE_moot-bridge"))
            .arg("--config")
            .arg(&config_path)
            .stdin(Stdio::from(File::open(&input_path).expect("open regular-file stdin"))),
    ).expect("spawn bridge with regular-file stdin");
    let output = child.wait(CHILD_EXIT_BOUND).unwrap_or_else(|error| panic!("{error}"));
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let lines = client_lines(&output.stdout);
    assert_eq!(lines.len(), 2, "one refusal, then the next request's reply");
    let refusal = parse_reply(lines[0]);
    assert_eq!(refusal["error"]["code"], json!(-32700));
    assert_eq!(refusal["id"], Value::Null);
    assert_eq!(refusal["error"]["message"], json!("client frame exceeds 4 MiB"));
    let reply = parse_reply(lines[1]);
    assert_eq!(reply["id"], json!("r2"));
    assert_eq!(reply["result"]["echo"], json!("r2"));
    assert_eq!(client_lengths(&rig.log_a), vec![next.len()], "only the next request is forwarded");
    assert!(client_lengths(&rig.log_b).is_empty(), "neither frame is mirrored");
}

// MARK: - Backend replies

/// A relayed reply one byte under the cap reaches the client at its own length, with the request's
/// id intact.
///
/// A regression that cuts a reply at or below the cap shows up as a shorter line here, or as an
/// error line.
#[cfg(unix)]
#[test]
fn backend_reply_one_byte_under_cap_is_relayed() {
    let rig = Rig::new("reply-under");
    let reply = BigReply {
        when: R1_WHEN,
        bytes: REPLY_CAP - 1,
        text: "",
    };
    let request = format!("{}\n", small_call("r1"));
    let session = rig.run(Some(&reply), None, request.as_bytes());
    session.result.expect("the run must succeed");

    let lines = client_lines(&session.out);
    assert_eq!(lines.len(), 1, "one relayed reply and nothing else");
    assert_eq!(lines[0].len(), REPLY_CAP - 1, "the reply is relayed at its own length");
    assert!(
        lines[0].starts_with("{\"jsonrpc\":\"2.0\",\"id\":\"r1\","),
        "the relayed reply carries the request's id"
    );
    assert!(
        lines[0].as_bytes() == big_reply_bytes("r1", &reply),
        "the entire reply must be relayed verbatim"
    );
}

/// A relayed reply of exactly the cap reaches the client at its own length, with the request's id
/// intact.
///
/// A regression that refuses a reply at the cap shows up as an error line here instead.
#[cfg(unix)]
#[test]
fn backend_reply_at_cap_is_relayed() {
    let rig = Rig::new("reply-at");
    let reply = BigReply {
        when: R1_WHEN,
        bytes: REPLY_CAP,
        text: "",
    };
    let request = format!("{}\n", small_call("r1"));
    let session = rig.run(Some(&reply), None, request.as_bytes());
    session.result.expect("the run must succeed");

    let lines = client_lines(&session.out);
    assert_eq!(lines.len(), 1, "one relayed reply and nothing else");
    assert_eq!(lines[0].len(), REPLY_CAP, "the reply is relayed at its own length");
    assert!(
        lines[0].starts_with("{\"jsonrpc\":\"2.0\",\"id\":\"r1\","),
        "the relayed reply carries the request's id"
    );
    assert!(
        lines[0].as_bytes() == big_reply_bytes("r1", &reply),
        "the entire reply must be relayed verbatim"
    );
}

/// A reply one byte over the cap to a relayed request is not sent to the client. The client gets
/// a -32603 error with the request's id and the message `backend stubA reply exceeds 16 MiB`. The
/// bridge discards the rest of the over-cap line, so the next request reads its own reply from
/// the same backend.
///
/// A regression that relays the over-cap reply shows up as a reply line of 16 MiB in place of the
/// error. A regression that does not discard the rest of the line shows up as the next reply
/// being read out of step.
#[cfg(unix)]
#[test]
fn backend_reply_over_cap_is_internal_error_and_stays_in_step() {
    let rig = Rig::new("reply-over");
    let reply = BigReply {
        when: R1_WHEN,
        bytes: REPLY_CAP + 1,
        text: "",
    };
    let input = format!("{}\n{}\n", small_call("r1"), small_call("r2"));
    let session = rig.run(Some(&reply), None, input.as_bytes());
    session.result.expect("an over-cap reply must not end the run");

    let lines = client_lines(&session.out);
    assert_eq!(lines.len(), 2, "one error for r1, then one reply for r2");
    assert!(
        lines[0].len() < 4096,
        "the over-cap reply must not reach the client; the client received {} bytes",
        lines[0].len()
    );

    let error = parse_reply(lines[0]);
    assert_eq!(
        error.as_object().expect("error reply is an object").keys().map(String::as_str)
            .collect::<std::collections::BTreeSet<_>>(),
        ["jsonrpc", "id", "error"].into_iter().collect(),
        "the error has exactly the JSON-RPC error envelope keys"
    );
    assert_eq!(error["id"], json!("r1"), "the error carries the request's id");
    assert_eq!(error["error"]["code"], json!(-32603), "the error is an internal error");
    assert_eq!(
        error["error"]["message"],
        json!("backend stubA reply exceeds 16 MiB"),
        "the error names the backend and the cap"
    );
    assert!(error.get("result").is_none(), "the error carries no result");

    let next = parse_reply(lines[1]);
    assert_eq!(next["id"], json!("r2"));
    assert_eq!(
        next["result"]["echo"],
        json!("r2"),
        "the next exchange must read r2's own reply"
    );
}

// MARK: - Secondary and handshake

/// A mirrored write whose secondary reply is one byte over the cap counts as one secondary
/// failure. The client's reply is the primary's, unchanged.
///
/// The secondary's over-cap reply is a valid mootText write confirmation: its first text item
/// begins `filed memory <UUID>`, and the bytes after the UUID are padding that the confirmation
/// does not read. A regression that reads the reply in full counts it as confirmed, so the
/// failure count stays at 0.
#[cfg(unix)]
#[test]
fn mirror_reply_over_cap_counts_a_secondary_failure() {
    let dir = ScratchDir::new(&format!("moot bridge frame-cap {} mirror", std::process::id()));
    let script = dir.write("stub.awk", STUB_PROGRAM);
    let primary_log = dir.write("primary.log", "");
    let secondary_log = dir.write("secondary.log", "");
    let confirming = BigReply {
        when: MIRROR_WHEN,
        bytes: REPLY_CAP + 1,
        text: "filed memory 0f8fad5b-d9cb-469f-a165-70867728950e",
    };

    let primary = start_backend("stubA", &stub_command(&script, &primary_log, None));
    let secondary = start_backend(
        "stubB",
        &stub_command(&script, &secondary_log, Some(&confirming)),
    );
    let mut server = BridgeServer::new(
        vec![
            BridgeBackend {
                transport: primary,
                name: "stubA".to_string(),
                verb_map: verb_map(json!({
                    "write": "stub_write",
                    "query": "stub_query",
                    "contentArg": "content",
                    "queryArg": "query",
                    "constantArgs": {}
                })),
            },
            BridgeBackend {
                transport: secondary,
                name: "stubB".to_string(),
                verb_map: verb_map(json!({
                    "write": "stub_write",
                    "query": "stub_query",
                    "contentArg": "content",
                    "queryArg": "query",
                    "constantArgs": {},
                    "resultFormat": { "kind": "mootText" }
                })),
            },
        ],
        0,
    );

    let client_line = json!({
        "jsonrpc": "2.0",
        "id": "m1",
        "method": "tools/call",
        "params": { "name": "stub_write", "arguments": { "content": "remember this" } }
    })
    .to_string();
    let client_reply = server
        .handle_message(&client_line)
        .expect("a request gets a reply");
    let stats = server.stats().snapshot();
    // Each stub logs a line before it replies, so the logs are complete before this drop.
    drop(server);

    assert_eq!(
        parse_reply(&client_reply),
        json!({ "jsonrpc": "2.0", "id": "m1", "result": { "tools": [], "echo": "m1" } }),
        "the client's reply must be the primary's reply, unchanged"
    );
    assert_eq!(
        client_lengths(&primary_log).len(),
        1,
        "the client's write must reach the primary once"
    );
    assert_eq!(
        client_lengths(&secondary_log).len(),
        1,
        "the mirrored write must reach the secondary once"
    );
    assert_eq!(
        stats.secondary_failure_count, 1,
        "a mirror whose reply is over the cap counts as one secondary failure"
    );
}

/// An initialize reply one byte over the cap fails the start of that backend. The error text is
/// exact: `backend stubB initialize failed: backend stubB reply exceeds 16 MiB`.
///
/// A regression that reads the over-cap reply in full shows up as a successful start, which is
/// reported as an unexpected Ok.
#[cfg(unix)]
#[test]
fn handshake_reply_over_cap_fails_backend_start() {
    let rig = Rig::new("handshake-over");
    let reply = BigReply {
        when: INITIALIZE_WHEN,
        bytes: REPLY_CAP + 1,
        text: "",
    };
    let session = rig.run(None, Some(&reply), &[]);
    let err = session
        .result
        .expect_err("an initialize reply over the cap must fail the start")
        .to_string();
    assert_eq!(
        err,
        "backend stubB initialize failed: backend stubB reply exceeds 16 MiB"
    );
}
