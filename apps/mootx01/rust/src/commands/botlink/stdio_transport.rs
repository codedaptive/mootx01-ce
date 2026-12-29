use std::io::{BufRead, BufReader, Write};
use std::process::{Command as Proc, Stdio};

use serde_json::Value;

use super::{build_frame, Transport};

pub(super) fn stdio_transport(db: Option<String>) -> Transport {
    Transport {
        kind: "stdio".to_string(),
        endpoint: None,
        send: Box::new(move |frame, expect_id| {
            let exe = std::env::current_exe()
                .map_err(|e| format!("cannot resolve binary: {e}"))?;
            let mut cmd = Proc::new(&exe);
            cmd.arg("serve");
            if let Some(name) = db.as_deref() {
                cmd.args(["--db", name]);
            }
            let mut child = cmd
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                // Inherit stderr: serve subprocess banners go to OUR stderr, never
                // stdout. An unread stderr pipe can deadlock chatty tools — the
                // botLink contract routes all serve diagnostics through stderr.
                // This deliberately differs from query/subprocess_call.rs which uses Stdio::null()
                // (query's callers are human-readable; botLink's callers are AI
                // agents that must see no banner contamination on stdout).
                .stderr(Stdio::inherit())
                .spawn()
                .map_err(|e| format!("cannot spawn serve subprocess: {e}"))?;

            let mut stdin = child.stdin.take().expect("piped stdin");
            let stdout = child.stdout.take().expect("piped stdout");

            let init = build_frame(1, "initialize", &serde_json::json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {"name": "mootx01-botlink", "version": crate::CURRENT_VERSION}
            }));

            let send_result = (|| -> std::io::Result<()> {
                stdin.write_all(init.as_bytes())?;
                stdin.write_all(b"\n")?;
                stdin.write_all(frame)?;
                stdin.write_all(b"\n")?;
                stdin.flush()
            })();
            if let Err(e) = send_result {
                let _ = child.kill();
                return Err(format!("subprocess write failed: {e}"));
            }
            drop(stdin); // close → server exits after responding (stdin-closed loop)

            // Notification: write the frame, drop stdin, wait, return Ok(None).
            if expect_id.is_none() {
                let _ = child.wait();
                return Ok(None);
            }

            // Read stdout lines until a frame whose "id" Value-EQUALS the request's
            // id. Value equality handles both integer and string ids — rpc forwards
            // caller-authored ids verbatim; the comparison works regardless of
            // whether the id is JSON number 2 or the string "abc".
            let mut result = None;
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                if v.get("id") == expect_id.map(|id| id) {
                    result = Some(v);
                    break;
                }
            }
            let _ = child.wait();
            result.ok_or_else(|| "no response from serve subprocess".to_string()).map(Some)
        }),
    }
}
