//! backend.rs — a raw, verbatim, id-preserving stdio JSON-RPC forwarder to one
//! MCP backend.
//!
//! Launches the configured stdio command, then exchanges newline-delimited
//! JSON-RPC over its stdin/stdout. The bridge issues one request at a time per
//! backend, so a response is matched to its request by ORDERING on the single
//! transport. Request ids are preserved on the primary path (the client cannot
//! tell it is not talking to the backend directly) and made disjoint on the
//! secondary fan-out path.
//!
//! The command string is operator-supplied and treated at CLI-argument trust
//! level. `BackendCommand::parse` splits it into words with shell-style quoting
//! (no expansion): leading `NAME=value` words become environment assignments on
//! the child, and the first other word is the program.

mod backend_command;
mod backend_command_impl;
mod backend_error;
mod backend_error_display;
mod backend_error_error;
mod raw_mcp_backend;

pub use backend_command::BackendCommand;
pub use backend_error::BackendError;
pub use raw_mcp_backend::RawMcpBackend;
