//! The MCP server's stderr is the null device.
//!
//! The test needs a real `sh` server spawned through `McpStdioClient::connect`; it writes
//! what its stderr is to a temp file, which the test reads.

use std::time::Duration;

use vault_kit::McpStdioClient;

/// Bounds the test's wait for initialization, not a blocked worker thread;
/// the worker is detached rather than joined on timeout.
fn connect_within(args: &[&str], timeout: Duration) -> McpStdioClient {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(McpStdioClient::connect(
            "sh",
            &args.iter().map(String::as_str).collect::<Vec<_>>(),
            &[],
        ));
    });
    receiver
        .recv_timeout(timeout)
        .unwrap_or_else(|error| panic!("connect must return a result within {timeout:?}: {error}"))
        .expect("initialize is answered")
}

/// The server's stderr is the null device because inherited stderr could alias
/// the stdin pipe's read end.
#[test]
fn child_stderr_is_the_null_device() {
    let directory = crate::common::TempPath::dir("mcp-stderr");
    let result_path = directory.path().join("stderr");
    let script = r#"read line; if [ /dev/fd/2 -ef /dev/null ]; then r=null; else r=other; fi; printf '%s\n' "$r" > "$1"; echo '{"jsonrpc":"2.0","id":1,"result":{}}'; exec sleep 5"#;
    let _client = connect_within(
        &[
            "-c",
            script,
            "sh",
            result_path.to_str().expect("result path is UTF-8"),
        ],
        Duration::from_secs(10),
    );
    let content = std::fs::read_to_string(&result_path).expect("read stderr result");
    assert_eq!(content.trim(), "null");
}
