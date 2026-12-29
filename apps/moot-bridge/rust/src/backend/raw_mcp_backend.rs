use std::io::BufReader;
use std::process::{Child, ChildStdin};

mod raw_mcp_backend_drop;
mod raw_mcp_backend_impl;

/// Raw, verbatim, id-preserving stdio JSON-RPC forwarder to one MCP backend.
pub struct RawMcpBackend {
    pub name: String,
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
}
