// daemon_client.rs — raw std::net HTTP/1.0 GET client for proxying the resident
// ARIA daemon's read endpoints into the moot-mgr console.
//
// No external HTTP crates — raw TcpStream only (the no-new-external-dep rule
// applies to this host layer). The client issues GET, not POST, with a
// 3-second total per-request timeout so the console degrades gracefully when
// the daemon is down.
//
// CONTENT-SAFETY: this module transports only classification codes, FDC heading
// labels (from the bundled taxonomy), and integer counts from /api/lattice; and
// estate metadata (UUIDs, names, kinds, backend strings, mount states) from
// /api/admin/estates. No memory/rung content ever crosses this surface — the
// daemon itself enforces that contract on its read endpoints.
//
// Daemon address resolution for a manager with no per-instance base (`None`):
//   1. `ARIA_MCP_API_BASE` env var  → parse host and port (http://host:port).
//   2. The daemon's bound port from its `daemon.port` file, on 127.0.0.1.
//   3. Default: `http://127.0.0.1:4242`.
//
// Each item lives in its own file under `daemon_client/`; this file holds the `mod` lines
// and re-exports, so every item is reachable as `crate::daemon_client::X`.

mod deadline_stream;
mod deadline_stream_read;
mod deadline_stream_write;
mod default_base;
mod get;
mod get_capped;
mod max_proxy_response_bytes;
mod parse_base_url;
mod parse_port_file_contents;
mod proxy_get_error;
mod proxy_get_error_from_io_error;
mod read_capped_response;
mod remaining_timeout;
mod resolved_addr;
mod timeout;

pub use default_base::DEFAULT_BASE;
pub use get::get;
pub use parse_base_url::parse_base_url;
pub use resolved_addr::resolved_addr;

#[cfg(test)]
mod tests;
