use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use super::{McpCallResult, McpClientError, McpStdioClient};

impl McpStdioClient {
    /// Spawn the server and perform the MCP `initialize` handshake.
    ///
    /// `program` is the MCP server binary (e.g. `"mempalace-mcp"`); `args` are
    /// its positional arguments (e.g. `&["--palace", "/tmp/p"]`); `env` is a
    /// slice of `(key, value)` pairs injected into the child's environment in
    /// addition to the inherited environment. The server is spawned directly
    /// (no shell) so shell metacharacters in paths or arguments are never
    /// interpreted — the values are passed byte-for-byte to `execvp`.
    pub fn connect(
        program: &str,
        args: &[&str],
        env: &[(&str, &str)],
    ) -> Result<Self, McpClientError> {
        let mut cmd = Command::new(program);
        cmd.args(args);
        for (k, v) in env {
            cmd.env(k, v);
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| McpClientError::Protocol("child has no stdin".to_owned()))?;
        let stdout = BufReader::new(
            child
                .stdout
                .take()
                .ok_or_else(|| McpClientError::Protocol("child has no stdout".to_owned()))?,
        );
        let mut client = Self {
            child,
            stdin,
            stdout,
            next_request_id: 1,
        };
        client.send_request(
            "initialize",
            serde_json::json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "mootx01-pump", "version": "1.0.0" }
            }),
        )?;
        Ok(client)
    }

    /// Call `tools/list` and return the raw result JSON.
    pub fn list_tools(&mut self) -> Result<Vec<u8>, McpClientError> {
        let result = self.send_request("tools/list", serde_json::json!({}))?;
        serde_json::to_vec(&result).map_err(|e| McpClientError::Protocol(e.to_string()))
    }

    /// Call one tool by name with the given arguments. Returns the text blocks
    /// from the MCP `content` array plus the raw result JSON.
    pub fn call_tool(
        &mut self,
        name: &str,
        arguments: serde_json::Value,
    ) -> Result<McpCallResult, McpClientError> {
        let result = self.send_request(
            "tools/call",
            serde_json::json!({ "name": name, "arguments": arguments }),
        )?;
        let mut text_blocks = Vec::new();
        if let Some(content) = result.get("content").and_then(|c| c.as_array()) {
            for block in content {
                if block.get("type").and_then(|t| t.as_str()) == Some("text") {
                    if let Some(text) = block.get("text").and_then(|t| t.as_str()) {
                        text_blocks.push(text.to_owned());
                    }
                }
            }
        }
        let raw = serde_json::to_vec(&result).map_err(|e| McpClientError::Protocol(e.to_string()))?;
        Ok(McpCallResult {
            text_blocks,
            raw_result_json: raw,
        })
    }

    // MARK: JSON-RPC core

    /// Send one JSON-RPC request and return its `result` value. Errors on a
    /// JSON-RPC `error` object or transport failure.
    fn send_request(
        &mut self,
        method: &str,
        params: serde_json::Value,
    ) -> Result<serde_json::Value, McpClientError> {
        let id = self.next_request_id;
        self.next_request_id += 1;
        let envelope = serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params
        });
        let mut line = serde_json::to_vec(&envelope)
            .map_err(|e| McpClientError::Protocol(e.to_string()))?;
        line.push(b'\n'); // MCP stdio framing: one object per line.
        self.stdin.write_all(&line)?;
        self.stdin.flush()?;

        // Read newline-delimited lines until one carries a non-empty JSON
        // object; skip blank lines.
        loop {
            let mut buf = String::new();
            let n = self.stdout.read_line(&mut buf)?;
            if n == 0 {
                return Err(McpClientError::Protocol(
                    "stdio stream closed before a full message".to_owned(),
                ));
            }
            let trimmed = buf.trim();
            if trimmed.is_empty() {
                continue;
            }
            let response: serde_json::Value = serde_json::from_str(trimmed)
                .map_err(|e| McpClientError::Protocol(e.to_string()))?;
            if let Some(error) = response.get("error") {
                let message = error
                    .get("message")
                    .and_then(|m| m.as_str())
                    .unwrap_or("unknown JSON-RPC error");
                return Err(McpClientError::Protocol(format!("JSON-RPC error: {message}")));
            }
            return response
                .get("result")
                .cloned()
                .ok_or_else(|| McpClientError::Protocol("response had no result".to_owned()));
        }
    }
}
