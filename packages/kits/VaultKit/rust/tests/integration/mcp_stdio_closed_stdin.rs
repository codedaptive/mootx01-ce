//! A request to an MCP server that closed its stdin is a typed error.
//!
//! The test spawns a real `sh` server through `McpStdioClient::connect` and runs alone
//! in a re-executed copy of this program. On macOS Rust creates pipes with `pipe()` and
//! sets close-on-exec in a second step, so a process another test in this binary spawns
//! at the same moment could inherit the stdin pipe's read end and keep it open; running
//! alone in a fresh process removes those spawns.

use std::process::{Command, Stdio};

use vault_kit::{McpClientError, McpStdioClient};

/// The server reads the initialize request, closes its stdin, and only then answers
/// initialize and exits. Because the close comes before the answer, the client's next
/// request meets a closed stdin. Rust's runtime ignores SIGPIPE, so a failed write comes
/// back as a typed error instead of ending the process.
const SCRIPT: &str = r#"IFS= read -r line; exec 0<&-; printf '%s\n' '{"jsonrpc":"2.0","id":1,"result":{}}'"#;

#[test]
fn a_request_to_a_server_that_closed_its_stdin_is_a_typed_error() {
    let thread = std::thread::current();
    let name = thread.name().expect("libtest must name the test thread");
    let marker = format!("isolated test body: {name}");
    if std::env::var("VAULTKIT_ISOLATED_TEST").ok().as_deref() != Some(name) {
        let output = Command::new(std::env::current_exe().expect("current test executable"))
            .args(["--exact", name, "--nocapture", "--test-threads=1"])
            .env("VAULTKIT_ISOLATED_TEST", name)
            .stdin(Stdio::null())
            .output()
            .expect("run isolated test");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success()
                && stdout.lines().any(|line| line.starts_with("test result: ok. 1 passed; 0 failed;"))
                && stderr.lines().any(|line| line == marker),
            "isolated test {name} must run its body and pass exactly once; status {:?}; stdout:\n{stdout}\nstderr:\n{stderr}",
            output.status
        );
        return;
    }
    eprintln!("{marker}");
    let mut client = McpStdioClient::connect("sh", &["-c", SCRIPT], &[]).expect("initialize is answered");
    // Whether the OS reports a broken pipe on the write or EOF on the read is a race the client does not control.
    match client.list_tools() {
        Err(McpClientError::Io(error)) if error.kind() == std::io::ErrorKind::BrokenPipe => {}
        Err(McpClientError::Protocol(message)) if message == "stdio stream closed before a full message" => {}
        other => panic!("expected a broken pipe or a closed stream, got {other:?}"),
    }
}
