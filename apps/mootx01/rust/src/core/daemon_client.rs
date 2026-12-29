//! core/daemon_client.rs — minimal loopback HTTP/1.1 client for the resident
//! daemon's MCP transport (std-only; one JSON-RPC frame per POST, mirroring
//! the server's stateless route()).
//!
//! Resolution order for the daemon address (§3): explicit URL → daemon.port
//! file → default 4242.
//!
//! The index of `daemon_client/`, one item per file.

mod alive;
mod default_port;
mod port_from_url;
mod post_frame;
mod post_frame_within;
mod resolved_port;

pub use alive::alive;
pub use default_port::DEFAULT_PORT;
pub use port_from_url::port_from_url;
pub use post_frame::post_frame;
pub use post_frame_within::post_frame_within;
pub use resolved_port::resolved_port;
