//! commands/query/subprocess_call.rs — the stdio transport: one short-lived
//! `mootx01 serve` child per query.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command as Proc, Stdio};

/// Spawn `mootx01 serve [--db name]` (stdio), send initialize + tools/call,
/// return the id=2 response.
pub(super) fn subprocess_call(
    db: Option<&str>,
    init: &str,
    call: &str,
) -> Result<serde_json::Value, String> {
    let exe = std::env::current_exe().map_err(|e| format!("mootx01 query: {e}"))?;
    let mut cmd = Proc::new(exe);
    cmd.arg("serve");
    if let Some(name) = db {
        cmd.args(["--db", name]);
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("mootx01 query: cannot spawn serve subprocess: {e}"))?;

    let mut stdin = child.stdin.take().expect("piped stdin");
    let stdout = child.stdout.take().expect("piped stdout");

    let send = (|| -> std::io::Result<()> {
        stdin.write_all(init.as_bytes())?;
        stdin.write_all(b"\n")?;
        stdin.write_all(call.as_bytes())?;
        stdin.write_all(b"\n")?;
        stdin.flush()
    })();
    if let Err(e) = send {
        let _ = child.kill();
        return Err(format!("mootx01 query: subprocess write failed: {e}"));
    }
    drop(stdin); // close → server exits after responding (stdin-closed loop)

    let mut result = None;
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        if v.get("id").and_then(|i| i.as_i64()) == Some(2) {
            result = Some(v);
            break;
        }
    }
    let _ = child.wait();
    result.ok_or_else(|| "mootx01 query: no response from serve subprocess".to_string())
}
