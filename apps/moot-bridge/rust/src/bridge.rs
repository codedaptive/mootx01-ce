//! bridge.rs — the bridging MCP memory server.
//!
//! An AI client launches this process as its single memory MCP server. The bridge:
//!   1. initialize — both backends are handshaked at startup (in start_backend.rs) before
//!      the loop, so the first write reaches two live, initialized servers.
//!   2. tools/list — returns the PRIMARY's tool list PLUS two bridge-owned tools:
//!      `bridge_set_primary { backend }` and `bridge_status`.
//!   3. WRITE-classified tools/call — forward to the primary verbatim. If a reply
//!      is received and its callback succeeds, translate through the secondary's
//!      verbMap and await any exchange. The secondary response is NOT
//!      returned; a secondary FAILURE is counted and swallowed. A secondary
//!      reply that passes the transport and error checks still counts as a
//!      failure unless `confirms_write` accepts it (SPEC § 5 B-6).
//!   4. READ-classified (query) and ANY unclassifiable tools/call — primary only,
//!      verbatim, id-preserving. Unclassifiable calls are NOT blind-fanned out.
//!   5. bridge-owned calls — handled inside the bridge; never touch a backend.
//!      bridge_set_primary swaps which backend serves reads + whose response is
//!      returned, effective on the very next call.
//!   6. notifications — a VALID JSON-RPC envelope with no id is forwarded to
//!      BOTH backends, no response awaited. A send that fails is reported as one
//!      `[bridge] notification to <name> failed: <detail>` diagnostic line, and the
//!      run continues.
//!   7. unreadable frames — a line that is not valid JSON, or that is valid JSON
//!      but not a JSON-RPC envelope, is REJECTED here: the client receives a
//!      JSON-RPC error (parseError -32700 / invalidRequest -32600, null id) and
//!      NO backend ever sees the line. The bridge is the boundary; a frame it
//!      cannot read is a frame the backends should never receive. Forwarding one
//!      as a notification would leave the backend's own parseError response
//!      unread on its stdout, and the next send_and_receive would consume that
//!      stale error instead of its own result — skewing every response from then
//!      on until the process restarts.
//!
//! SAFETY (dual-write rule): a WRITE is mirrored to the secondary as a re-issued
//! call, sent after the reply callback succeeds and awaited before the next client
//! line is read. A callback error prevents mirroring; a primary transport error
//! also skips it. Both targets must be writable and intended for population.
//! For tests: scratch backends only.

mod bridge_backend;
mod bridge_call_type;
mod bridge_server;
mod confirms_write;
mod frame_disposition;

pub use bridge_backend::BridgeBackend;
pub use bridge_call_type::BridgeCallType;
pub use bridge_server::BridgeServer;
pub use confirms_write::confirms_write;
pub use frame_disposition::FrameDisposition;

pub const SET_PRIMARY_TOOL: &str = "bridge_set_primary";
pub const STATUS_TOOL: &str = "bridge_status";

/// JSON-RPC 2.0 code for a frame that is not valid JSON at all.
pub const PARSE_ERROR_CODE: i64 = -32700;
/// JSON-RPC 2.0 code for valid JSON that is not a valid JSON-RPC envelope.
pub const INVALID_REQUEST_CODE: i64 = -32600;
