use crate::scratch::ScratchDir;
use crate::stub_program::{logging_awk_command, STUB_PROGRAM};
use moot_bridge::backend::RawMcpBackend;
use moot_bridge::config::BridgeConfig;
use moot_bridge::run_bridge;
use serde_json::{json, Value};
use std::io::BufReader;
use std::path::{Path, PathBuf};

const BARRIER_A: &str = r#"{"jsonrpc":"2.0","id":99,"method":"initialize","params":{}}"#;
const SWITCH_TO_B: &str = r#"{"jsonrpc":"2.0","id":98,"method":"tools/call","params":{"name":"bridge_set_primary","arguments":{"backend":"stubB"}}}"#;
pub(crate) const BARRIER_B: &str = r#"{"jsonrpc":"2.0","id":97,"method":"initialize","params":{}}"#;

pub(crate) fn backend_entry(name: &str, command: &str) -> Value {
    json!({
        "name": name,
        "command": command,
        "verbMap": { "write": "stub_write", "query": "stub_query", "constantArgs": {} }
    })
}

pub(crate) fn handshake_line() -> String {
    json!({
        "jsonrpc": "2.0", "id": 0, "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "moot-bridge", "version": "0.1.0" }
        }
    })
    .to_string()
}

pub(crate) fn handshake(transport: &mut RawMcpBackend) {
    let reply = transport
        .send_and_receive(&handshake_line())
        .expect("initialize is answered");
    let parsed: Value = serde_json::from_str(&reply).expect("initialize reply is JSON");
    assert!(parsed.is_object(), "{} initialize reply is not a JSON object", transport.name);
    assert!(parsed.get("error").is_none(), "{} initialize reply carries an error", transport.name);
    assert!(
        parsed.get("result").is_some(),
        "{} initialize reply has no result: {reply}",
        transport.name
    );
}

pub(crate) fn raw_log(path: &Path) -> Vec<u8> {
    std::fs::read(path).expect("backend log")
}

pub(crate) struct StubRig {
    _dir: ScratchDir,
    pub(crate) config: BridgeConfig,
    pub(crate) log_a: PathBuf,
    pub(crate) log_b: PathBuf,
}

impl StubRig {
    pub(crate) fn new(label: &str) -> StubRig {
        let dir = ScratchDir::new(&format!(
            "moot bridge frame-rejection {} {}",
            std::process::id(),
            label
        ));
        let script = dir.write("stub.awk", STUB_PROGRAM);
        let log_a = dir.write("backendA.log", "");
        let log_b = dir.write("backendB.log", "");

        let config: BridgeConfig = serde_json::from_value(json!({
            "backendA": backend_entry("stubA", &logging_awk_command(&log_a, &script)),
            "backendB": backend_entry("stubB", &logging_awk_command(&log_b, &script)),
            "primary": "stubA"
        }))
        .expect("stub config must decode");

        StubRig {
            _dir: dir,
            config,
            log_a,
            log_b,
        }
    }

    pub(crate) fn drive(&self, lines: &[&str]) -> Vec<Value> {
        let (before, after) = self.drive_with_tail(lines, "");
        assert!(after.is_empty(), "responses after the settle sequence: {after:?}");
        before
    }

    pub(crate) fn drive_with_tail(&self, lines: &[&str], tail: &str) -> (Vec<Value>, Vec<Value>) {
        let mut all: Vec<&str> = lines.to_vec();
        all.extend_from_slice(&[BARRIER_A, SWITCH_TO_B, BARRIER_B]);
        let input = all.join("\n") + "\n" + tail;

        let mut out: Vec<u8> = Vec::new();
        let mut diagnostics: Vec<u8> = Vec::new();
        run_bridge(
            &self.config,
            BufReader::new(std::io::Cursor::new(input.into_bytes())),
            &mut out,
            &mut diagnostics,
        )
        .expect("run_bridge");

        let responses: Vec<Value> = String::from_utf8_lossy(&out)
            .lines()
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();

        let start = responses
            .iter()
            .rposition(|r| r["id"] == json!(99))
            .expect("barrier A unanswered");
        assert!(responses.len() >= start + 3, "settle sequence incomplete: {responses:?}");
        assert_eq!(responses[start + 1]["id"], json!(98), "primary flip unanswered");
        assert_eq!(responses[start + 2]["id"], json!(97), "barrier B unanswered");

        (responses[..start].to_vec(), responses[start + 3..].to_vec())
    }

    pub(crate) fn lines_received_by_a(&self) -> Vec<String> {
        self.client_lines(&self.log_a, BARRIER_A)
    }

    pub(crate) fn lines_received_by_b(&self) -> Vec<String> {
        self.client_lines(&self.log_b, BARRIER_B)
    }

    fn client_lines(&self, path: &Path, barrier: &str) -> Vec<String> {
        let mut lines: Vec<String> = std::fs::read_to_string(path)
            .unwrap_or_default()
            .lines()
            .map(String::from)
            .collect();
        assert_eq!(
            lines.first().map(String::as_str),
            Some(handshake_line().as_str()),
            "every backend is handshaked at startup"
        );
        lines.remove(0);
        assert_eq!(
            lines.pop().as_deref(),
            Some(barrier),
            "the settle barrier must be the last line this backend saw"
        );
        lines
    }
}
