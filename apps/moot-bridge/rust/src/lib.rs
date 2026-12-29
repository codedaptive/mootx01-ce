//! moot-bridge — a bridging MCP memory server.
//!
//! An AI client launches this as its single memory MCP server. A `tools/call` named
//! in the primary's `verbMap.write` is mirrored to the other backend (e.g. MemPalace
//! or mootx01); other requests go to the current PRIMARY only, and the AI flips the
//! primary mid-session via the `bridge_set_primary` tool. The crate is
//! self-contained: it has no FFI in either direction.
//!
//! The library exposes the testable pieces (config, stats, classify/translate,
//! the run driver); `main.rs` wires stdin/stdout and the backend processes.

pub mod backend;
pub mod config;
pub mod bridge;
pub mod stats;

mod backend_initialize_message;
mod bounded_line;
mod bridge_error;
mod bridge_error_display;
mod bridge_error_error;
mod check_initialize_reply;
mod compact_initialize_error;
mod initialize_failed;
mod read_bounded_line;
mod run_bridge;
mod start_backend;

pub use bridge_error::BridgeError;
pub use run_bridge::run_bridge;
use backend_initialize_message::backend_initialize_message;
use bounded_line::BoundedLine;
use check_initialize_reply::check_initialize_reply;
use compact_initialize_error::compact_initialize_error;
use initialize_failed::initialize_failed;
use read_bounded_line::read_bounded_line;
use start_backend::start_backend;

/// Maximum client-frame bytes before `\n`, including any trailing `\r`: 4 MiB.
pub const CLIENT_FRAME_MAX_BYTES: usize = 4 * 1024 * 1024;
/// Maximum backend-reply bytes before `\n`, including any trailing `\r`: 16 MiB.
pub const BACKEND_REPLY_MAX_BYTES: usize = 16 * 1024 * 1024;
