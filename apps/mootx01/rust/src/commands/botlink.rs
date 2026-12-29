//! commands/botlink.rs — `mootx01 botlink`: the explicit AI data path for
//! cloud agents whose only channel to this Mac is a permissioned one-shot
//! shell. One invocation performs one MCP operation and exits.
//!
//! stdout contract: exactly ONE JSON value per invocation, no banners, no
//! log lines. All diagnostics belong on stderr. Exit codes are normative:
//!
//! | Code | Meaning |
//! |------|---------|
//! |    0 | MCP result with isError false/absent (stdout: result JSON) |
//! |    2 | Tool ran, isError true (stdout: raw result object) |
//! |    1 | Transport/daemon/parse failure (stdout: {"error":…,"ok":false}) |
//! |   64 | Usage / bad argv / non-loopback --http (same shape as 1) |
//!
//! Exit 2 vs 0 is load-bearing: a failed recall must be distinguishable from
//! a dead hop without parsing prose.
//!
//! SECURITY BOUNDARY: the estate never leaves the Mac. botLink is a local
//! hop, not a server. `validate_loopback_http` is the gate: any `--http`
//! value that is not 127.0.0.1 / localhost / [::1] over plain http is
//! rejected BEFORE any request is constructed (fails CLOSED, exit 64, zero
//! requests sent).

mod call_engine;
mod http_transport;
mod is_error_result;
mod list_engine;
mod max_stdin_frame_bytes;
mod outcome;
mod overlay_arguments;
mod parse_args_json;
mod parse_kv_arguments;
mod parse_pong;
mod ping_engine;
mod pong_fields;
mod read_stdin_frame;
mod resolve_transport;
mod rpc_engine;
mod run;
mod serialize_stdout;
mod stdio_transport;
mod tool_error;
mod transport;
mod transport_debug;
mod validate_loopback_http;
mod validated_loopback_url;

pub use call_engine::call_engine;
pub use list_engine::list_engine;
pub use outcome::Outcome;
pub use parse_kv_arguments::parse_kv_arguments;
pub use ping_engine::ping_engine;
pub use resolve_transport::resolve_transport;
pub use rpc_engine::rpc_engine;
pub use run::run;
pub use serialize_stdout::serialize_stdout;
pub use transport::Transport;
pub use validate_loopback_http::validate_loopback_http;
pub use validated_loopback_url::ValidatedLoopbackUrl;

use crate::core::build_frame::build_frame;
use http_transport::http_transport;
use is_error_result::is_error_result;
use max_stdin_frame_bytes::MAX_STDIN_FRAME_BYTES;
use overlay_arguments::overlay_arguments;
use parse_args_json::parse_args_json;
use parse_pong::parse_pong;
use pong_fields::PongFields;
use read_stdin_frame::read_stdin_frame;
use stdio_transport::stdio_transport;
use tool_error::TOOL_ERROR;

#[cfg(test)]
mod tests;
