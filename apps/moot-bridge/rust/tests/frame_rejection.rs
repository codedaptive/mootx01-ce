// codechi:test zit
//! frame_rejection.rs — regression tests for client frames the bridge must refuse,
//! plus the startup handshake and notification-failure paths that the same stub
//! rig exercises.
//!
//! The defect these tests exist to keep out: if a malformed client line is
//! indistinguishable from a valid id-less notification — both yielding `None`
//! for `id`, both taking the notification branch — the raw bytes go to BOTH
//! backends. A JSON-RPC backend answers a malformed frame with a parseError,
//! nothing reads that response, and the NEXT send_and_receive consumes it
//! instead of its own result. Every response after that is skewed by one for the
//! life of the process. The bridge must therefore refuse such a frame at the
//! boundary.
//!
//! Layers of proof here:
//!
//!   1. `BridgeServer::classify_frame` unit tests: the three-way split itself,
//!      and the parseError/invalidRequest distinction, with no process and no I/O.
//!
//!   2. Agreement vectors (frame agreement, SPEC § 5 B-1): the R1-R20 and A1-A6 lists. The
//!      Swift port's frame-rejection tests assert the same frames with the same expectations.
//!      Rust is the reference, and serde_json is not changed.
//!
//!   3. A wired suite that drives the real `run_bridge` loop against two stub
//!      backends. The stubs append every line they receive to a log file, which
//!      is the only way to assert that a rejected frame reaches no backend. The
//!      stubs answer a frame they cannot parse with a parseError, as a real
//!      backend does, so the desynchronization is reproduced rather than assumed.
//!      The rig's directory name contains a space and its command strings quote
//!      their paths, so this suite also proves quoted launch commands work (backend command
//!      parsing).
//!
//!   4. Startup handshake failures (SPEC § 5 B-11) and notification send failure diagnostics
//!      (SPEC § 5 B-2), driven through `run_bridge` against small stubs.
//!
//! The stub backends are `/usr/bin/awk` and `/bin/sh` scripts in a temporary
//! directory, so the suite has no dependency on mempalace-mcp or mootx01 being
//! installed.

#[cfg(unix)]
use crate::child_wait::{ChildWait, CHILD_EXIT_BOUND};
#[cfg(unix)]
use crate::scratch::ScratchDir;
#[cfg(unix)]
use crate::stub_rig::{backend_entry, StubRig};
use moot_bridge::bridge::{BridgeServer, FrameDisposition, INVALID_REQUEST_CODE, PARSE_ERROR_CODE};
#[cfg(unix)]
use moot_bridge::config::BridgeConfig;
#[cfg(unix)]
use moot_bridge::{run_bridge, BridgeError};
use serde_json::{json, Value};
#[cfg(unix)]
use std::io::BufReader;
#[cfg(unix)]
use std::path::Path;

// MARK: - Unit: the three-way split

/// A well-formed request carrying an id classifies as `Request`, and the method
/// and id the classifier extracted are the ones downstream uses.
#[test]
fn request_with_id_is_a_request() {
    let line = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#;
    match BridgeServer::classify_frame(line) {
        FrameDisposition::Request { method, id, .. } => {
            assert_eq!(method, "tools/list");
            assert_eq!(id, serde_json::json!(1));
        }
        other => panic!("expected Request, got {other:?}"),
    }
}

/// A well-formed envelope with no id is a genuine notification — the one case
/// that legitimately reaches both backends.
#[test]
fn envelope_without_id_is_a_notification() {
    let line = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    assert_eq!(
        BridgeServer::classify_frame(line),
        FrameDisposition::Notification
    );
}

/// An explicit `"id": null` is a REQUEST, not a notification: JSON-RPC 2.0
/// permits a null id, and the classifier tests for presence of the key rather
/// than for a non-null value.
#[test]
fn explicit_null_id_is_still_a_request() {
    let line = r#"{"jsonrpc":"2.0","id":null,"method":"tools/list"}"#;
    match BridgeServer::classify_frame(line) {
        FrameDisposition::Request { method, id, .. } => {
            assert_eq!(method, "tools/list");
            assert_eq!(id, Value::Null);
        }
        other => panic!("expected Request for an explicit null id, got {other:?}"),
    }
}

/// Unparseable bytes are a parseError (-32700) — the frame never became JSON, so
/// there is nothing to say about its envelope.
#[test]
fn unparseable_line_is_parse_error() {
    for bad in ["{", "not json at all", r#"{"jsonrpc": "2.0""#, r#"{"a":}"#] {
        match BridgeServer::classify_frame(bad) {
            FrameDisposition::Reject { code, .. } => {
                assert_eq!(code, PARSE_ERROR_CODE, "wrong code for {bad}")
            }
            other => panic!("expected Reject for {bad}, got {other:?}"),
        }
    }
}

/// Valid JSON that is not a JSON-RPC envelope is invalidRequest (-32600), NOT
/// parseError. Collapsing the two would tell a client "bad JSON" when the JSON
/// was fine and only the envelope was wrong.
#[test]
fn valid_json_that_is_not_an_envelope_is_invalid_request() {
    let not_envelopes = [
        "[1,2,3]",                                // bare array
        r#""just a string""#,                     // bare string
        "42",                                     // bare number
        "true",                                   // bare bool
        "null",                                   // bare null
        "{}",                                     // object, no fields
        r#"{"id":1,"method":"tools/list"}"#,      // no jsonrpc
        r#"{"jsonrpc":"1.0","id":1,"method":"x"}"#, // wrong jsonrpc version
        r#"{"jsonrpc":"2.0","id":1}"#,            // no method
        r#"{"jsonrpc":"2.0","id":1,"method":7}"#, // method is not a string
    ];
    for line in not_envelopes {
        match BridgeServer::classify_frame(line) {
            FrameDisposition::Reject { code, .. } => {
                assert_eq!(code, INVALID_REQUEST_CODE, "wrong code for {line}")
            }
            other => panic!("expected Reject for {line}, got {other:?}"),
        }
    }
}

/// The two codes are the JSON-RPC 2.0 standard values, matching the ones
/// AriaMcpKit's backend answers with. A client must not be able to tell whether
/// its bad frame was refused by the bridge or by a backend.
#[test]
fn codes_match_the_jsonrpc_standard() {
    assert_eq!(PARSE_ERROR_CODE, -32700);
    assert_eq!(INVALID_REQUEST_CODE, -32600);
}

// MARK: - Agreement vectors (frame agreement, SPEC § 5 B-1): the Swift port asserts the same frames
//
// Each vector is a client frame whose outcome SPEC § 5 B-1 fixes for both ports.
// These vectors describe what serde_json accepts and refuses.

/// This file's `{H}` shorthand: the members every agreement frame carries.
const H: &str = r#""jsonrpc":"2.0","method":"x""#;

/// The nesting depth at which serde_json refuses a frame built by `nested_frame`
/// (R20). The Swift port uses the same value, with the same comment, in its own
/// agreement test.
///
/// The value is the smallest bracket count serde_json refuses for that frame. The
/// pin test `serde_json_refusal_boundary_is_the_pinned_nesting` checks it against
/// the installed serde_json: serde_json 1.0.151 starts its `remaining_depth` at 128
/// (src/de.rs:63) and spends one level per `[` or `{`, so the outer object is one
/// of those levels. A serde_json upgrade that moves the limit fails the pin test,
/// and R20 and A6 must then be re-derived in both ports.
const SERDE_JSON_REFUSED_NESTING: usize = 127;

/// One JSON object holding `{H}` followed by `tail`. `tail` starts with the comma
/// that joins it to `H`, or is empty, so a vector reads as `{{H},"params":...}`.
fn frame(tail: &str) -> String {
    format!("{{{}{}}}", H, tail)
}

/// The R20 frame: `{H},"params":` with `depth` opening brackets and the same
/// number of closing brackets.
fn nested_frame(depth: usize) -> String {
    frame(&format!(r#","params":{}{}"#, "[".repeat(depth), "]".repeat(depth)))
}

/// Asserts the bridge refuses `line` with a parseError (-32700), as SPEC § 5 B-1
/// requires of both ports for frames serde_json refuses.
fn assert_refused(label: &str, line: &str) {
    match BridgeServer::classify_frame(line) {
        FrameDisposition::Reject { code, .. } => assert_eq!(
            code, PARSE_ERROR_CODE,
            "{label}: refused with the wrong code for {line:?}"
        ),
        other => panic!("{label}: expected Reject for {line:?}, got {other:?}"),
    }
}

/// Asserts the bridge accepts `line` as a notification (no id).
fn assert_notification(label: &str, line: &str) {
    assert_eq!(
        BridgeServer::classify_frame(line),
        FrameDisposition::Notification,
        "{label}: expected a notification for {line:?}"
    );
}

/// Asserts the bridge accepts `line` as a request with the given method and id.
fn assert_request(label: &str, line: &str, method: &str, id: Value) {
    match BridgeServer::classify_frame(line) {
        FrameDisposition::Request { method: got_method, id: got_id, .. } => {
            assert_eq!(got_method, method, "{label}: method for {line:?}");
            assert_eq!(got_id, id, "{label}: id for {line:?}");
        }
        other => panic!("{label}: expected Request for {line:?}, got {other:?}"),
    }
}

// R1-R20: must be refused with -32700 in both ports.

#[test]
fn r01_trailing_comma_in_object_is_refused() {
    assert_refused("R1", r#"{"jsonrpc":"2.0","method":"notifications/x",}"#);
}

#[test]
fn r02_trailing_comma_in_array_is_refused() {
    assert_refused("R2", &frame(r#","params":[1,]"#));
}

#[test]
fn r03_byte_order_mark_before_the_object_is_refused() {
    assert_refused("R3", &format!("\u{feff}{}", frame("")));
}

#[test]
fn r04_leading_zero_is_refused() {
    assert_refused("R4", &frame(r#","params":[01]"#));
}

#[test]
fn r05_nan_is_refused() {
    assert_refused("R5", &frame(r#","params":[NaN]"#));
}

#[test]
fn r06_infinity_is_refused() {
    assert_refused("R6", &frame(r#","params":[Infinity]"#));
}

#[test]
fn r07_negative_infinity_is_refused() {
    assert_refused("R7", &frame(r#","params":[-Infinity]"#));
}

#[test]
fn r08_raw_control_character_in_a_string_is_refused() {
    // A real tab (U+0009) inside the JSON string, which RFC 8259 forbids unescaped.
    assert_refused("R8", &frame(",\"params\":[\"a\tb\"]"));
}

#[test]
fn r09_invalid_escape_is_refused() {
    assert_refused("R9", &frame(r#","params":["\x"]"#));
}

#[test]
fn r10_lone_high_surrogate_escape_is_refused() {
    assert_refused("R10", &frame(r#","params":["\ud800"]"#));
}

#[test]
fn r11_lone_low_surrogate_escape_is_refused() {
    assert_refused("R11", &frame(r#","params":["\udc00"]"#));
}

#[test]
fn r12_number_overflowing_f64_is_refused() {
    assert_refused("R12", &frame(r#","params":[1e400]"#));
}

#[test]
fn r13_integer_overflowing_f64_is_refused() {
    // 1 followed by 400 zeros: 10^400 is above f64::MAX.
    assert_refused("R13", &frame(&format!(r#","params":[1{}]"#, "0".repeat(400))));
}

#[test]
fn r14_trailing_characters_after_the_object_are_refused() {
    assert_refused("R14", &format!("{} x", frame("")));
}

#[test]
fn r15_two_values_on_one_line_are_refused() {
    assert_refused("R15", &format!("{}{{}}", frame("")));
}

#[test]
fn r16_single_quoted_strings_are_refused() {
    assert_refused("R16", r#"{'jsonrpc':'2.0','method':'x'}"#);
}

#[test]
fn r17_unquoted_keys_are_refused() {
    assert_refused("R17", r#"{jsonrpc:"2.0",method:"x"}"#);
}

#[test]
fn r18_comment_is_refused() {
    assert_refused("R18", r#"{"jsonrpc":"2.0","method":"x"/*c*/}"#);
}

#[test]
fn r19a_leading_plus_in_a_number_is_refused() {
    assert_refused("R19 [+1]", &frame(r#","params":[+1]"#));
}

#[test]
fn r19b_leading_decimal_point_is_refused() {
    assert_refused("R19 [.5]", &frame(r#","params":[.5]"#));
}

#[test]
fn r19c_trailing_decimal_point_is_refused() {
    assert_refused("R19 [1.]", &frame(r#","params":[1.]"#));
}

#[test]
fn r19d_hexadecimal_number_is_refused() {
    assert_refused("R19 [0x1]", &frame(r#","params":[0x1]"#));
}

#[test]
fn r19e_exponent_without_digits_is_refused() {
    assert_refused("R19 [1e]", &frame(r#","params":[1e]"#));
}

#[test]
fn r19f_bare_minus_is_refused() {
    assert_refused("R19 [-]", &frame(r#","params":[-]"#));
}

#[test]
fn r20_nesting_at_the_serde_json_refusal_depth_is_refused() {
    assert_refused("R20", &nested_frame(SERDE_JSON_REFUSED_NESTING));
}

// A1-A6: must be accepted identically in both ports.

#[test]
fn a1_surrogate_pair_written_as_the_literal_character_is_a_notification() {
    assert_notification("A1", &frame(r#","params":["😀"]"#));
}

#[test]
fn a1b_surrogate_pair_escape_is_a_notification() {
    // The escaped form of the same character. R10 and R11 refuse the lone halves;
    // this pair is the form they must not be confused with.
    assert_notification("A1b", &frame(r#","params":["\uD83D\uDE00"]"#));
}

#[test]
fn a2_number_edge_forms_are_a_notification() {
    assert_notification(
        "A2",
        &frame(r#","params":[1e308,-0,0.5e-3,12345678901234567890123,1e-400]"#),
    );
}

#[test]
fn a3_leading_and_trailing_json_whitespace_is_a_notification() {
    // A space and a tab before the object, a space after it.
    assert_notification("A3", &format!(" \t{} ", frame("")));
}

#[test]
fn duplicate_method_key_keeps_the_last_value() {
    assert_request(
        "A4",
        r#"{"jsonrpc":"2.0","id":1,"method":"a","method":"b"}"#,
        "b",
        json!(1),
    );
}

#[test]
fn a5_non_ascii_strings_are_a_notification() {
    // The first string is precomposed U+00E9. The second is `e` followed by the
    // combining acute U+0301: the same visible letter, different bytes.
    assert_notification("A5", &frame(",\"params\":[\"\u{e9}\",\"e\u{301}\"]"));
}

#[test]
fn a6_nesting_one_below_the_refusal_depth_is_a_notification() {
    assert_notification("A6", &nested_frame(SERDE_JSON_REFUSED_NESTING - 1));
}

/// Pins SERDE_JSON_REFUSED_NESTING to the installed serde_json. The smallest bracket
/// count that `nested_frame` refuses must be the constant, and one fewer must be
/// accepted. If this fails, the R20 and A6 vectors no longer sit on the boundary
/// and must be re-derived in both ports.
/// Rust-only: pins serde_json's nesting depth; Swift has no corresponding probe.
#[test]
fn serde_json_refusal_boundary_is_the_pinned_nesting() {
    let smallest_refused = (1..=256usize)
        .find(|&depth| serde_json::from_str::<Value>(&nested_frame(depth)).is_err());
    assert_eq!(
        smallest_refused,
        Some(SERDE_JSON_REFUSED_NESTING),
        "serde_json now refuses a different nesting depth for nested_frame"
    );
    assert!(
        serde_json::from_str::<Value>(&nested_frame(SERDE_JSON_REFUSED_NESTING - 1)).is_ok(),
        "one below the refusal depth must still parse"
    );
}

// MARK: - Startup handshake failures (SPEC § 5 B-11) and notification send failures (SPEC § 5 B-2)

/// Answers the startup initialize with a line that is not a JSON object (startup handshake
/// failure, B-11).
#[cfg(unix)]
const NOT_AN_OBJECT_PROGRAM: &str = r#"
{
    print "[1,2,3]"
    fflush()
}
"#;

/// Answers the startup initialize with an object that has neither `result` nor
/// `error` (startup handshake failure, B-11).
#[cfg(unix)]
const NO_RESULT_PROGRAM: &str = r#"
{
    print "{\"jsonrpc\":\"2.0\",\"id\":1}"
    fflush()
}
"#;

/// Answers initialize with a trailing comma, which is invalid JSON (startup handshake failure,
/// B-11).
#[cfg(unix)]
const TRAILING_COMMA_PROGRAM: &str = r#"
{
    print "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{},}"
    fflush()
}
"#;

/// Records the backend process's own PID before answering initialize, then stays
/// alive reading stdin so a startup handshake failure teardown can prove the process is stopped.
#[cfg(unix)]
const RECORD_PID_PROGRAM: &str = r#"
printf '%s\n' "$$" > "$1"
IFS= read -r line || exit 1
printf '%s\n' '{"jsonrpc":"2.0","id":0,"result":{}}'
while IFS= read -r line; do :; done
"#;

/// A healthy stub: answers every line that carries a numeric id with a result that
/// echoes the id. Lines without an id get no reply, as a notification requires.
#[cfg(unix)]
const ECHO_PROGRAM: &str = r#"
{
    if (match($0, /"id"[ ]*:[ ]*[0-9]+/)) {
        id_text = substr($0, RSTART, RLENGTH)
        sub(/^"id"[ ]*:[ ]*/, "", id_text)
        printf "{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{\"tools\":[],\"echo\":%s}}\n", id_text, id_text
    }
    fflush()
}
"#;

/// A backend that reads the startup initialize, closes its stdin, and only then
/// writes the handshake result (notification send failure, B-2). The client's notification is
/// written after that result is read, so it finds no reader and fails with EPIPE. The ordering
/// comes from this script's own sequence of writes, not from a sleep. The final `sleep` keeps
/// the process alive until the bridge stops it.
#[cfg(unix)]
const DEAD_AFTER_HANDSHAKE_SCRIPT: &str = r#"
read -r line
exec 0<&-
printf '%s\n' '{"jsonrpc":"2.0","id":0,"result":{"tools":[],"echo":0}}'
exec sleep 5
"#;

/// The client's notification in the notification send failure test: no id, so it is forwarded
/// to both backends and owes no response.
#[cfg(unix)]
const INITIALIZED_NOTIFICATION: &str = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;

/// The client's request in the notification send failure test, sent to the primary.
#[cfg(unix)]
const INITIALIZE_REQUEST: &str = r#"{"jsonrpc":"2.0","id":5,"method":"initialize","params":{}}"#;

/// Runs an awk stub with its path quoted so spaces stay within one argument.
#[cfg(unix)]
fn awk_command(script: &Path) -> String {
    format!("/usr/bin/awk -f \"{}\"", script.display())
}

/// Runs a sh stub with its path quoted so spaces stay within one argument.
#[cfg(unix)]
fn sh_command(script: &Path) -> String {
    format!("/bin/sh \"{}\"", script.display())
}

/// What one `run_bridge` call produced: its return value, the responses it wrote to
/// the client, and the diagnostics it wrote.
#[cfg(unix)]
struct Run {
    result: Result<(), BridgeError>,
    responses: Vec<Value>,
    diagnostics: String,
}

/// Runs `run_bridge` with primary `stubA` and the two given backends, over `input`.
#[cfg(unix)]
fn run_with_backends(backend_a: Value, backend_b: Value, input: &str) -> Run {
    let config: BridgeConfig = serde_json::from_value(json!({
        "backendA": backend_a,
        "backendB": backend_b,
        "primary": "stubA"
    }))
    .expect("config must decode");

    let mut out: Vec<u8> = Vec::new();
    let mut diagnostics: Vec<u8> = Vec::new();
    let result = run_bridge(
        &config,
        BufReader::new(std::io::Cursor::new(input.as_bytes())),
        &mut out,
        &mut diagnostics,
    );

    let responses: Vec<Value> = String::from_utf8_lossy(&out)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    Run {
        result,
        responses,
        diagnostics: String::from_utf8_lossy(&diagnostics).into_owned(),
    }
}

/// Startup handshake (B-11): both healthy initialize replies allow startup and client EOF shuts
/// down cleanly without any client response.
#[cfg(unix)]
#[test]
fn result_reply_completes_the_start() {
    let dir = ScratchDir::new(&format!("moot bridge handshake {}healthy", std::process::id()));
    let healthy = dir.write("echo.awk", ECHO_PROGRAM);

    let run = run_with_backends(
        backend_entry("stubA", &awk_command(&healthy)),
        backend_entry("stubB", &awk_command(&healthy)),
        "",
    );
    run.result.expect("healthy handshakes and client EOF must succeed");
    assert!(run.responses.is_empty(), "startup must not answer the client");
    assert!(run.diagnostics.contains("[bridge] ready:"), "{}", run.diagnostics);
}

/// Startup handshake (B-11): a trailing comma makes an initialize reply invalid even when the
/// object otherwise carries a result.
#[cfg(unix)]
#[test]
fn trailing_comma_reply_fails_the_start() {
    let dir = ScratchDir::new(&format!("moot bridge handshake {}trailing-comma", std::process::id()));
    let healthy = dir.write("echo.awk", ECHO_PROGRAM);
    let malformed = dir.write("trailing-comma.awk", TRAILING_COMMA_PROGRAM);

    let run = run_with_backends(
        backend_entry("stubA", &awk_command(&healthy)),
        backend_entry("stubB", &awk_command(&malformed)),
        "",
    );
    let err = run
        .result
        .expect_err("a trailing comma in initialize must fail the start")
        .to_string();
    assert_eq!(err, "backend stubB initialize failed: reply is not a JSON object");
}

/// Startup handshake (B-11): the executable reports a failed secondary handshake, exits
/// non-zero, and stops the primary process that has already completed its handshake.
#[cfg(unix)]
#[test]
fn failed_secondary_start_stops_the_primary_and_exits_nonzero() {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let dir = ScratchDir::new(&format!("moot bridge handshake {} cleanup", std::process::id()));
    let script = dir.write("record-pid.sh", RECORD_PID_PROGRAM);
    let pid_path = dir.root.join("primary.pid");
    // Both paths need quotes: the directory's space must survive command parsing
    // and the shell receives the PID path as its single first argument.
    let command = format!("/bin/sh \"{}\" \"{}\"", script.display(), pid_path.display());
    let config = json!({
        "backendA": backend_entry("stubA", &command),
        "backendB": backend_entry("stubB", "/usr/bin/true"),
        "primary": "stubA"
    });
    let config_path = dir.write("config.json", &serde_json::to_string(&config).expect("encode config"));
    let mut child = ChildWait::spawn(
        Command::new(env!("CARGO_BIN_EXE_moot-bridge"))
            .arg("--config")
            .arg(&config_path)
            .stdin(Stdio::null()),
    ).expect("run moot-bridge binary");
    let output = child.wait(CHILD_EXIT_BOUND).unwrap_or_else(|error| {
        // A startup teardown regression may leave the primary holding inherited stderr.
        // Stop that stub even when output collection times out. `/bin/kill` exits immediately.
        if let Ok(pid) = std::fs::read_to_string(&pid_path) {
            let _ = Command::new("/bin/kill").args(["-KILL", pid.trim()]).status();
        }
        panic!("{error}");
    });

    // The PID is recorded before the handshake reply, so startup cannot reach
    // the secondary without making the primary's identity available here.
    let pid = std::fs::read_to_string(&pid_path)
        .expect("primary must record its own PID")
        .trim()
        .parse::<std::num::NonZeroU32>()
        .expect("primary PID must be a positive integer")
        .to_string();
    // Allow the shared hang bound for teardown; each probe checks actual liveness
    // rather than treating an elapsed delay as proof of process termination.
    // `/bin/kill` probes and cleanup exit immediately; they do not wait for the target.
    let deadline = Instant::now() + CHILD_EXIT_BOUND;
    let stopped = loop {
        let alive = Command::new("/bin/kill")
            .args(["-0", &pid])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("probe primary process")
            .success();
        if !alive {
            break true;
        }
        if Instant::now() >= deadline {
            break false;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    if !stopped {
        // A failing teardown assertion must not leave the test's stub running.
        let _ = Command::new("/bin/kill").args(["-KILL", &pid]).status();
    }
    assert!(stopped, "primary process {pid} still exists after bridge exit");
    assert!(!output.status.success(), "failed startup must exit non-zero");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("moot-bridge error:"), "{stderr}");
    assert!(stderr.contains("backend stubB initialize failed"), "{stderr}");
}

/// Startup handshake (B-11): the executable reports a failed primary handshake and exits
/// non-zero. The primary is `/usr/bin/true`, which exits without answering `initialize`, so the
/// start fails on stubA before stubB is started. The error names stubA.
#[cfg(unix)]
#[test]
fn failed_primary_start_exits_nonzero() {
    use std::process::{Command, Stdio};

    let dir = ScratchDir::new(&format!("moot bridge primary {} start", std::process::id()));
    let config = json!({
        "backendA": backend_entry("stubA", "/usr/bin/true"),
        "backendB": backend_entry("stubB", "/usr/bin/true"),
        "primary": "stubA"
    });
    let config_path = dir.write("config.json", &serde_json::to_string(&config).expect("encode config"));
    let mut child = ChildWait::spawn(
        Command::new(env!("CARGO_BIN_EXE_moot-bridge"))
            .arg("--config")
            .arg(&config_path)
            .stdin(Stdio::null()),
    ).expect("run moot-bridge binary");
    let output = child.wait(CHILD_EXIT_BOUND).unwrap_or_else(|error| panic!("{error}"));

    assert!(!output.status.success(), "failed primary startup must exit non-zero");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("moot-bridge error:"), "{stderr}");
    assert!(stderr.contains("backend stubA initialize failed"), "{stderr}");
}

/// Startup handshake (B-11): startup diagnostics compact the original error token without changing
/// member order, duplicate members, numeric lexemes, or string escape lexemes.
#[cfg(unix)]
#[test]
fn error_reply_fails_the_start() {
    let vectors = [
        (r#"ordinary_unsorted_error"#, r#"{"jsonrpc":"2.0","id":1,"error":{"message":"refused","code":-32600}}"#, r#"{"message":"refused","code":-32600}"#),
        (r#"null"#, r#"{"error":null}"#, r#"null"#),
        (r#"true"#, r#"{"error":true}"#, r#"true"#),
        (r#"false"#, r#"{"error":false}"#, r#"false"#),
        (r#"numeric_lexemes"#, r#"{"error":[-0,1.2300,1E+02,9007199254740993,1e-400]}"#, r#"[-0,1.2300,1E+02,9007199254740993,1e-400]"#),
        (r#"nested_whitespace_duplicates"#, r#"{ "error" : { "z" : [ 1, { "b" : 2, "a" : 3 } ], "a" : 1, "a" : 2 } }"#, r#"{"z":[1,{"b":2,"a":3}],"a":1,"a":2}"#),
        (r#"string_whitespace_and_escapes"#, r#"{"error":" a  b \t \n \r \b \f \/ \" \\ "}"#, r#"" a  b \t \n \r \b \f \/ \" \\ ""#),
        (r#"unicode_lexemes"#, r#"{"error":["é😀","\u00e9\uD83D\uDE00"]}"#, r#"["é😀","\u00e9\uD83D\uDE00"]"#),
        (r#"escaped_error_key"#, r#"{"err\u006fr" : { "z" : 1, "a" : 2 }}"#, r#"{"z":1,"a":2}"#),
        (r#"last_error_key"#, r#"{"error":{"ignored":1},"err\u006fr":null,"result":{}}"#, r#"null"#),
        (r#"error_precedes_result"#, r#"{"error":"kept","result":null}"#, r#""kept""#),
        (r#"result_precedes_error"#, r#"{"result":{},"error":[]}"#, r#"[]"#),
        (r#"nested_error_is_not_selected"#, r#"{"other":{"error":"decoy"},"error":{"error":"inside"}}"#, r#"{"error":"inside"}"#),
        (r#"delimiters_inside_string"#, r#"{"error":"} , ] : \"error\": [ {"}"#, r#""} , ] : \"error\": [ {""#),
        (r#"tabs_outside_strings"#, r#"{	"error"	:	[	1,	2	]	}"#, r#"[1,2]"#),
    ];
    let mut actual = Vec::new();
    let mut expected = Vec::new();
    for (label, reply, error_json) in vectors {
        let dir = ScratchDir::new(&format!("moot bridge handshake {}init-error-{label}", std::process::id()));
        let healthy = dir.write("echo.awk", ECHO_PROGRAM);
        // These fixtures contain no apostrophes. Shell single quotes and printf's
        // %s preserve every JSON byte; awk string literals would decode escapes.
        assert!(!reply.contains('\''), "fixture needs shell quoting: {label}");
        let script = format!("IFS= read -r line || exit 1\nprintf '%s\\n' '{reply}'\nwhile IFS= read -r line; do :; done\n");
        let refuses = dir.write("refuses.sh", &script);
        let run = run_with_backends(
            backend_entry("stubA", &awk_command(&healthy)),
            backend_entry("stubB", &sh_command(&refuses)),
            "",
        );
        let err = run.result.expect_err("an initialize error reply must fail the start").to_string();
        actual.push((label, err));
        expected.push((label, format!("backend stubB initialize failed: error reply: {error_json}")));
    }
    // Compare the full diagnostic for every vector, even when the first differs.
    assert_eq!(actual, expected);
}

/// Startup handshake (B-11): a backend that exits without answering the startup initialize
/// fails the start. `/usr/bin/true` is that backend. Whether the write or the read fails first
/// depends on timing, and both are transport failures.
#[cfg(unix)]
#[test]
fn backend_that_exits_without_answering_fails_the_start() {
    let dir = ScratchDir::new(&format!("moot bridge handshake {}exits-b", std::process::id()));
    let healthy = dir.write("echo.awk", ECHO_PROGRAM);

    let run = run_with_backends(
        backend_entry("stubA", &awk_command(&healthy)),
        backend_entry("stubB", "/usr/bin/true"),
        "",
    );
    let err = run
        .result
        .expect_err("a backend that exits without answering must fail the start")
        .to_string();
    assert!(err.contains("backend stubB initialize failed"), "{err}");
}

/// Startup handshake (B-11), primary position: the handshake of the primary is checked the same
/// way as the secondary's.
#[cfg(unix)]
#[test]
fn primary_that_exits_without_answering_fails_the_start() {
    let dir = ScratchDir::new(&format!("moot bridge handshake {}exits-a", std::process::id()));
    let healthy = dir.write("echo.awk", ECHO_PROGRAM);

    let run = run_with_backends(
        backend_entry("stubA", "/usr/bin/true"),
        backend_entry("stubB", &awk_command(&healthy)),
        "",
    );
    let err = run
        .result
        .expect_err("a primary that exits without answering must fail the start")
        .to_string();
    assert!(err.contains("backend stubA initialize failed"), "{err}");
}

/// Startup handshake (B-11): a reply that is not a JSON object fails the start.
#[cfg(unix)]
#[test]
fn non_object_reply_fails_the_start() {
    let dir = ScratchDir::new(&format!("moot bridge handshake {}not-object", std::process::id()));
    let healthy = dir.write("echo.awk", ECHO_PROGRAM);
    let garbled = dir.write("garbled.awk", NOT_AN_OBJECT_PROGRAM);

    let run = run_with_backends(
        backend_entry("stubA", &awk_command(&healthy)),
        backend_entry("stubB", &awk_command(&garbled)),
        "",
    );
    let err = run
        .result
        .expect_err("a non-object handshake reply must fail the start")
        .to_string();
    assert_eq!(err, "backend stubB initialize failed: reply is not a JSON object");
}

/// Startup handshake (B-11): a reply object with neither `result` nor `error` fails the start.
#[cfg(unix)]
#[test]
fn reply_without_result_fails_the_start() {
    let dir = ScratchDir::new(&format!("moot bridge handshake {}no-result", std::process::id()));
    let healthy = dir.write("echo.awk", ECHO_PROGRAM);
    let empty = dir.write("no-result.awk", NO_RESULT_PROGRAM);

    let run = run_with_backends(
        backend_entry("stubA", &awk_command(&healthy)),
        backend_entry("stubB", &awk_command(&empty)),
        "",
    );
    let err = run
        .result
        .expect_err("a handshake reply without a result must fail the start")
        .to_string();
    assert_eq!(err, "backend stubB initialize failed: reply has no result member");
}

/// Notification send failure (B-2): a notification that the backend refuses is reported once on
/// the diagnostics writer, and the run carries on. The request after it is answered by the
/// primary, and the notification gets no client response.
#[cfg(unix)]
#[test]
fn dead_secondary_is_reported_once_and_the_session_continues() {
    let dir = ScratchDir::new(&format!("moot bridge handshake {}notify", std::process::id()));
    let primary = dir.write("echo.awk", ECHO_PROGRAM);
    let dead = dir.write("dead.sh", DEAD_AFTER_HANDSHAKE_SCRIPT);
    let input = format!("{INITIALIZED_NOTIFICATION}\n{INITIALIZE_REQUEST}\n");

    let run = run_with_backends(
        backend_entry("stubA", &awk_command(&primary)),
        backend_entry("stubB", &sh_command(&dead)),
        &input,
    );
    run.result.expect("the run must continue past a refused notification");

    assert_eq!(
        run.responses.len(),
        1,
        "only the request is owed a response, got {:?}",
        run.responses
    );
    assert_eq!(run.responses[0]["id"], json!(5), "the request must be answered");
    assert!(run.responses[0].get("result").is_some(), "the request must succeed");

    let notes: Vec<&str> = run
        .diagnostics
        .lines()
        .filter(|l| l.starts_with("[bridge] notification to "))
        .collect();
    assert_eq!(
        notes.len(),
        1,
        "exactly one diagnostics line for the refused notification, got {notes:?}"
    );
    let detail = notes[0]
        .strip_prefix("[bridge] notification to stubB failed: ")
        .unwrap_or_else(|| panic!("the line must name stubB: {}", notes[0]));
    assert!(!detail.trim().is_empty(), "the line must carry the transport detail");
}

// MARK: - Wired: rejected frames reach no backend

/// A malformed line is answered by the BRIDGE with a parseError carrying a null
/// id, and reaches NEITHER backend.
///
/// A regression shows up as the malformed line taking the notification path:
/// both backend logs contain it and the client receives no error at all.
#[cfg(unix)]
#[test]
fn malformed_line_is_rejected_and_not_forwarded() {
    let rig = StubRig::new("malformed-rejected");
    let responses = rig.drive(&["{"]);

    assert_eq!(
        responses.len(),
        1,
        "the bridge owes the client exactly one error"
    );
    assert_eq!(
        responses[0]["error"]["code"],
        serde_json::json!(PARSE_ERROR_CODE)
    );
    assert_eq!(
        responses[0]["id"],
        Value::Null,
        "a refused frame has no id to echo"
    );

    assert!(
        rig.lines_received_by_a().is_empty(),
        "backend A must receive nothing at all, got {:?}",
        rig.lines_received_by_a()
    );
    assert!(
        rig.lines_received_by_b().is_empty(),
        "backend B must receive nothing at all, got {:?}",
        rig.lines_received_by_b()
    );
}

/// THE DESYNCHRONIZATION TEST. A malformed line followed by two valid requests:
/// each request must receive ITS OWN response.
///
/// A regression shows up as the malformed line being forwarded: each backend
/// answers it with an unread parseError, the id-1 request then reads that stale
/// error, and id 2 reads id 1's result, a skew that lasts the whole session.
#[cfg(unix)]
#[test]
fn malformed_line_does_not_desynchronize_the_session() {
    let rig = StubRig::new("malformed-desync");
    let responses = rig.drive(&[
        "{",
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{}}"#,
    ]);

    assert_eq!(responses.len(), 3, "one error plus one response per request");

    // The first response is the bridge's refusal; it is not correlated to any
    // request, so it carries a null id and must not be mistaken for one.
    assert_eq!(responses[0]["id"], Value::Null);
    assert!(responses[0].get("error").is_some());

    // Every subsequent response carries its OWN request's id. The stub echoes the
    // id it was asked with into `result.echo`, so a skew would show up as an echo
    // that disagrees with the envelope id.
    assert_eq!(responses[1]["id"], serde_json::json!(1));
    assert_eq!(responses[1]["result"]["echo"], serde_json::json!(1));
    assert_eq!(responses[2]["id"], serde_json::json!(2));
    assert_eq!(responses[2]["result"]["echo"], serde_json::json!(2));

    // And the malformed line reached neither backend, so neither had a stale
    // parseError sitting on its stdout to hand to the next reader.
    assert!(!rig.lines_received_by_a().iter().any(|l| l == "{"));
    assert!(!rig.lines_received_by_b().iter().any(|l| l == "{"));
}

/// Valid JSON that is not a JSON-RPC envelope is refused as invalidRequest and,
/// like a malformed frame, reaches no backend.
#[cfg(unix)]
#[test]
fn non_envelope_json_is_rejected_and_not_forwarded() {
    let rig = StubRig::new("non-envelope");
    let marker = r#"{"hello":"world"}"#;
    let responses = rig.drive(&[marker]);

    assert_eq!(responses.len(), 1);
    assert_eq!(
        responses[0]["error"]["code"],
        serde_json::json!(INVALID_REQUEST_CODE)
    );
    assert_eq!(responses[0]["id"], Value::Null);

    assert!(rig.lines_received_by_a().is_empty());
    assert!(rig.lines_received_by_b().is_empty());
}

/// A non-envelope that DOES carry an id is refused too, end to end.
///
/// Worth wiring separately from the id-less case: an id-bearing frame took the
/// request path, not the notification path, so it is refused for a different
/// reason and by a different branch. Only the classifier unifies them, and a
/// classifier is not the thing the client talks to.
#[cfg(unix)]
#[test]
fn non_envelope_with_an_id_is_rejected_and_not_forwarded() {
    let rig = StubRig::new("non-envelope-with-id");
    let marker = r#"{"id":7,"method":"tools/list"}"#; // no `jsonrpc` member
    let responses = rig.drive(&[marker]);

    assert_eq!(responses.len(), 1);
    assert_eq!(
        responses[0]["error"]["code"],
        serde_json::json!(INVALID_REQUEST_CODE)
    );
    // Null even though the frame carried id 7: the frame is not a JSON-RPC
    // message, so the bytes at `id` are not a JSON-RPC id to echo.
    assert_eq!(responses[0]["id"], Value::Null);

    assert!(rig.lines_received_by_a().is_empty());
    assert!(rig.lines_received_by_b().is_empty());
}

/// A GENUINE notification still reaches both backends, with no response to the
/// client. The rejection path must not close the notification path.
#[cfg(unix)]
#[test]
fn genuine_notification_still_reaches_both_backends() {
    let rig = StubRig::new("genuine-notification");
    let notification = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    let responses = rig.drive(&[notification]);

    assert!(responses.is_empty(), "a notification is owed no response");
    assert_eq!(rig.lines_received_by_a(), vec![notification.to_string()]);
    assert_eq!(rig.lines_received_by_b(), vec![notification.to_string()]);
}

/// The ordinary path is untouched: a request gets its own response back with its
/// own id.
#[cfg(unix)]
#[test]
fn normal_request_still_correlates() {
    let rig = StubRig::new("normal-request");
    let responses = rig.drive(&[
        r#"{"jsonrpc":"2.0","id":41,"method":"initialize","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":42,"method":"initialize","params":{}}"#,
    ]);

    assert_eq!(responses.len(), 2);
    assert_eq!(responses[0]["id"], serde_json::json!(41));
    assert_eq!(responses[0]["result"]["echo"], serde_json::json!(41));
    assert_eq!(responses[1]["id"], serde_json::json!(42));
    assert_eq!(responses[1]["result"]["echo"], serde_json::json!(42));
}

/// SPEC B-4: when the reply is written, the secondary has not logged a mirror;
/// the completed run has exactly one mirrored call.
#[cfg(unix)]
#[test]
fn primary_reply_reaches_the_client_before_the_mirror_is_sent() {
    struct SnapshotWriter<'a> {
        secondary_log: &'a Path,
        pending: Vec<u8>,
        replies: Vec<(Value, String)>,
    }

    impl std::io::Write for SnapshotWriter<'_> {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            for &byte in bytes {
                if byte == b'\n' {
                    let reply = serde_json::from_slice(&self.pending).expect("client reply is JSON");
                    let received = std::fs::read_to_string(self.secondary_log)?;
                    self.replies.push((reply, received));
                    self.pending.clear();
                } else {
                    self.pending.push(byte);
                }
            }
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    let rig = StubRig::new("primary-reply-before-mirror");
    let input = b"{\"jsonrpc\":\"2.0\",\"id\":41,\"method\":\"tools/call\",\"params\":{\"name\":\"stub_write\",\"arguments\":{\"content\":\"hello\"}}}\n";
    let mut out = SnapshotWriter {
        secondary_log: &rig.log_b,
        pending: Vec::new(),
        replies: Vec::new(),
    };
    run_bridge(&rig.config, BufReader::new(&input[..]), &mut out, Vec::new())
        .expect("run_bridge");

    let mirrored_calls = |log: &str| -> Vec<Value> {
        log.lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("backend log is JSON"))
            .filter(|line| line["method"] == "tools/call")
            .collect()
    };
    let secondary_log = std::fs::read_to_string(&rig.log_b).expect("secondary log");
    let mirrors = mirrored_calls(&secondary_log);
    assert_eq!(mirrors.len(), 1, "secondary receives exactly one mirrored call");
    assert_eq!(mirrors[0]["params"]["name"], "stub_write");
    assert_eq!(out.replies.len(), 1, "client receives one reply");
    assert_eq!(out.replies[0].0["id"], 41);
    assert_eq!(out.replies[0].0["result"]["echo"], 41, "client receives the primary reply");
    assert!(
        mirrored_calls(&out.replies[0].1).is_empty(),
        "primary reply must reach the client before the secondary receives the mirror"
    );
}
