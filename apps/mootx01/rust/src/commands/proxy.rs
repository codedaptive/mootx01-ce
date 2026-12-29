//! commands/proxy.rs — §4.7: stdio→HTTP bridge for clients that require a
//! stdio command entry (Claude Desktop).
//!
//! Reads newline-delimited JSON-RPC frames from stdin, POSTs each to the
//! resident daemon over loopback HTTP, and writes the response frame to
//! stdout. Notifications (202, empty body) produce no output, matching the
//! MCP stdio convention. Logging goes to stderr; stdout carries frames only.

mod daemon_frame_port;
mod daemon_port;
mod probe_read_timeout;
mod proxy_logger;
mod proxy_message;
mod run;
mod wait_endpoint;
mod writer_frame_sink;

pub use run::run;

#[cfg(test)]
mod tests;
