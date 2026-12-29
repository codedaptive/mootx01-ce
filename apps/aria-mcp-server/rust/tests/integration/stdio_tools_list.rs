// codechi:test zit
//! End-to-end stdio tools/list and EOF behavior.

use crate::support::Scratch;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// ARIA_MCP_SERVER_SPEC §8: stdio answers and exits on stdin close. §5 item 2:
/// --in-memory selects RuntimeEstate::InMemory with EstateOpening::TRANSIENT,
/// then EstateRegistry::new_inmemory_with (federate false, in-memory key custody,
/// no Keychain; R-326). Pins tool responses, child reaping, and scratch removal;
/// catches missing tools, a child left running or unreaped, or scratch that cannot be removed.
#[test]
fn stdio_tools_list_names_file_memory_and_memory_search_and_exits_on_stdin_close() {
    let scratch = Scratch::new();
    let mut command = Command::new(env!("CARGO_BIN_EXE_aria-mcp"));
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("MOOTX01_") {
            command.env_remove(key);
        }
    }
    command
        .arg("--in-memory")
        .env("HOME", &scratch.0)
        .env("CFFIXED_USER_HOME", &scratch.0)
        .env("XDG_DATA_HOME", &scratch.0)
        .current_dir(&scratch.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("spawn aria-mcp");
    let pid = child.id();
    let mut stdout = child.stdout.take().expect("piped stdout");
    let mut stderr = child.stderr.take().expect("piped stderr");
    let stdout_reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout.read_to_end(&mut bytes).expect("read stdout");
        bytes
    });
    let stderr_reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        stderr.read_to_end(&mut bytes).expect("read stderr");
        bytes
    });
    let mut stdin = child.stdin.take().expect("piped stdin");
    let write_result = stdin.write_all(concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-06-18\",\"capabilities\":{},\"clientInfo\":{\"name\":\"stdio-test\",\"version\":\"1.0\"}}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{}}\n"
    ).as_bytes());
    drop(stdin);

    let deadline = Instant::now() + Duration::from_secs(30);
    let timed_out = loop {
        if child.try_wait().expect("poll aria-mcp").is_some() {
            break false;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            break true;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let status = child.wait().expect("reap aria-mcp");
    let kill_probe = Command::new("/bin/kill")
        .arg("-0")
        .arg(pid.to_string())
        .output()
        .expect("probe reaped child");
    let stdout = stdout_reader.join().expect("join stdout reader");
    let stderr = stderr_reader.join().expect("join stderr reader");
    let stderr = String::from_utf8_lossy(&stderr);
    assert!(!timed_out, "aria-mcp timed out; stderr: {stderr}");
    assert_eq!(status.code(), Some(0), "stderr: {stderr}");
    assert!(
        stderr.contains("IN-MEMORY — exists only for this process (transient: no federation, no charters)"),
        "stderr: {stderr}"
    );
    assert!(!kill_probe.status.success(), "child still exists: {pid}");
    assert!(
        String::from_utf8_lossy(&kill_probe.stderr).contains("No such process"),
        "unexpected kill probe stderr: {}",
        String::from_utf8_lossy(&kill_probe.stderr)
    );
    write_result.expect("write JSON-RPC requests");

    let stdout = String::from_utf8(stdout).expect("UTF-8 stdout");
    let responses: Vec<serde_json::Value> = stdout
        .lines()
        .map(|line| serde_json::from_str(line).expect("JSON-RPC response"))
        .collect();
    let initialize = responses.iter().find(|response| response["id"] == 1)
        .expect("initialize response");
    assert!(initialize.get("result").is_some(), "initialize: {initialize}");
    assert!(initialize.get("error").is_none(), "initialize: {initialize}");
    let tools_list = responses.iter().find(|response| response["id"] == 2)
        .expect("tools/list response");
    let tools = tools_list["result"]["tools"].as_array().expect("tools/list result.tools");
    for name in ["moot_file_memory", "moot_memory_search"] {
        assert!(tools.iter().any(|tool| tool["name"] == name), "missing {name} in {tools_list}");
    }
    std::fs::remove_dir_all(&scratch.0).expect("remove scratch directory");
    assert!(!scratch.0.exists(), "scratch directory still exists");
}
