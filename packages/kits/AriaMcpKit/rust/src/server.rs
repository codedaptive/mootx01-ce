//! Stdio framing and the main server loop.
//!
//! Newline-delimited JSON, one object per line, no Content-Length header,
//! no embedded newlines. Reads from any `BufRead`, writes to any `Write`,
//! so the loop is testable with in-memory `Cursor<Vec<u8>>` readers.
//!
//! # Framing protocol
//!
//! Per the de-facto MCP stdio convention:
//! each frame is one compact JSON object followed by a single newline
//! (0x0A). The server reads lines, parses each as a JSON-RPC request,
//! dispatches it, and writes the response (if any) with a trailing newline.
//! stdout is reserved for JSON-RPC frames; diagnostics go to stderr.
//!
//! # ServerConfig
//!
//! Two constructors select the backend at startup:
//! - `for_estate(RuntimeEstate)` — the production entry point, called by
//!   `runtime::run`. The caller resolved the estate from the estate catalog
//!   (`--db`, `--in-memory`); a SQLite record opens as its kind decides, a
//!   PostgreSQL record at its connection string, `InMemory` in RAM. No
//!   environment value names an estate.
//! - `default_inmemory()` — unconditionally in-memory; preserved for tests.
//!
//! Wire surface (tools, schemas, JSON-RPC methods) is unchanged regardless
//! of which backend is selected. Persistence is server-internal only.
//!
//! This file lists the pieces under `server/`, one item per file, and
//! re-exports them so every `crate::server::X` path resolves.

mod dispatcher_from_config;
mod handle_frame;
mod max_frame_bytes;
mod read_line_capped;
mod redact_estate_secret;
mod redact_postgres_url;
mod refresh_sqlite_manifest;
mod run_stdio_loop;
mod runtime_estate;
mod server_config;
mod server_config_impl;
mod sqlite_estate_path;

#[cfg(test)]
mod manifest_recheck_pending_tests;
#[cfg(test)]
mod manifest_recheck_tests;
#[cfg(test)]
mod redact_estate_secret_tests;
#[cfg(test)]
mod redact_tests;
#[cfg(test)]
mod server_test_support;

pub(crate) use dispatcher_from_config::dispatcher_from_config;
pub(crate) use handle_frame::handle_frame;
pub use max_frame_bytes::MAX_FRAME_BYTES;
pub(crate) use read_line_capped::read_line_capped;
pub(crate) use redact_estate_secret::redact_estate_secret;
pub use redact_postgres_url::redact_postgres_url;
pub(crate) use refresh_sqlite_manifest::refresh_sqlite_manifest;
pub use run_stdio_loop::run_stdio_loop;
pub use runtime_estate::RuntimeEstate;
pub use server_config::ServerConfig;
pub(crate) use sqlite_estate_path::sqlite_estate_path;
