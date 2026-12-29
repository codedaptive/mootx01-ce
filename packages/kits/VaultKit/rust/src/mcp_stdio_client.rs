//! mcp_stdio_client — a minimal MCP client over a local stdio server, narrowed
//! to what the outbound pump needs: launch the server, do the MCP `initialize`
//! handshake, call `tools/list`, and call `tools/call`.
//!
//! Wire protocol: JSON-RPC 2.0, newline-delimited (one JSON object per line) —
//! the MCP stdio framing. The client is synchronous (blocking `std::process` +
//! `BufRead`), matching `DrawerMapping::export`. Requests are serialized by
//! construction (one method takes `&mut self`), so request ids stay monotonic
//! and reads/writes never interleave.
//!
//! Launch is via a direct argv vector (program + separate args + env dict) —
//! never via `sh -c`. The caller is responsible for splitting the program from
//! its arguments so that no shell metacharacter in a palace path or command
//! component can be interpreted.

mod mcp_call_result;
mod mcp_client_error;
mod mcp_stdio_client_drop;
mod mcp_stdio_client_methods;

pub use mcp_call_result::McpCallResult;
pub use mcp_client_error::McpClientError;

use std::io::BufReader;
use std::process::{Child, ChildStdin};

/// A client bound to one local stdio MCP server. Spawn with [`connect`]
/// (program + argv + env, no shell), then call [`list_tools`]/[`call_tool`];
/// the child is killed on drop.
///
/// [`connect`]: McpStdioClient::connect
/// [`list_tools`]: McpStdioClient::list_tools
/// [`call_tool`]: McpStdioClient::call_tool
pub struct McpStdioClient {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
    next_request_id: i64,
}

#[cfg(test)]
#[path = "mcp_stdio_client_tests.rs"]
mod tests;
