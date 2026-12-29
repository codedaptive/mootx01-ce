//! moot-mgr — the observer/manager + resident multi-plane host.
//!
//! A headless cross-platform server that:
//!   1. Owns the central ObserverSink `StatsStore` (SQLite) — the global
//!      monitoring on/off switch and the retention window. A PURE OBSERVER at
//!      the manager core: it never hosts an estate DB through the manager.
//!   2. Provisions estates and runs quiesce/drain through GeniusLocusKit (the
//!      admin plane) — the host's privileged writes, reached only via the gated
//!      control surface. It never removes an estate (ruling R-13 (MOOT_MGR_SPEC §16, Estate removal)).
//!   3. Serves the loopback HTTP read-API dashboard (read plane).
//!   4. Exposes a gated local IPC control channel (UDS on Unix, named pipe on
//!      Windows) for the admin/control plane.
//!   5. Runs the retention loop on the configured cadence.
//!
//! The internal architecture is idiomatic Rust. There is no FFI between the
//! ports (docs/reference/MOOT_MGR_SPEC.md), so this binary is a complete Rust
//! vertical: it calls no Swift code. This crate's own
//! source makes one set of foreign calls, the libc memory-lock calls in
//! resident_host/lock_memory_from_swap.rs; its dependencies link C code (SQLCipher with a
//! vendored OpenSSL, through rusqlite).
//!
//! ## Estate construction
//!
//! The estate-construction path uses two defaults:
//!   - The cache-on default (`EstateAdmin::resolve_cache_config`): unless the
//!     environment turns it off, the host wraps a LocusKit store in a CachingRowStore.
//!   - Provision-with-corpus: the host constructs estates via
//!     `EstateCoordinator::provision`, not `open`, so semantic BM25 recall is lit
//!     from the moment an estate is constructed.
//!   - The new-estate posture (`NewEstatePostureSource`): a new SQLite estate takes the
//!     encryption setting of the catalog record named `default` (S-222; not the active
//!     estate), read at each create and at host start. Only a
//!     readable plaintext setting gives a plaintext file; every other outcome gives a file
//!     encrypted under the estates directory's one install key, `<estates-dir>/db.key`.
//!
//! ## Scope
//!
//! The host builds for Linux, Windows and macOS and has no native GUI. It serves
//! the language-neutral web dashboard assets (HTML/CSS/JS) over the loopback HTTP
//! listener (see `static_assets`).

pub mod admin_payloads;
pub mod api_payloads;
pub mod bookmark;
pub mod control_channel;
// The lib tests share the integration tests' control socket path helper. `#[path]` here
// resolves relative to src/, so the path climbs one folder to the crate root.
#[cfg(test)]
#[path = "../tests/common/control_socket_path.rs"]
mod control_socket_path;
pub mod daemon_client;
pub mod estate_admin;
mod event_stream;
pub mod fatal_line;
pub mod http_read_api;
pub mod manager;
pub mod manager_cli;
pub mod manager_config;
pub mod manager_lane;
pub mod manager_prefs;
pub mod new_estate_posture;
pub mod resident_host;
pub mod sse_stream;
pub mod static_assets;
pub mod status_report;
pub mod topology_bridges;
pub mod topology_container_tallies;
pub mod topology_default_view;
pub mod topology_edge_cap;
pub mod topology_edge_counts;
pub mod topology_estate_row;
pub mod topology_estates_payload;
pub mod topology_level;
pub mod topology_level_container_decode;
pub mod topology_level_edge_decode;
pub mod topology_level_node_decode;
pub mod topology_level_payload;
pub mod topology_level_snapshot;
pub mod topology_null_as_default;
pub mod topology_room_drawer_cap;
pub mod topology_snapshot_counts;
pub mod topology_wire_bridge;
pub mod topology_wire_chest_group;
pub mod topology_wire_drawer;
pub mod topology_wire_edge;
pub mod topology_wire_room;
pub mod topology_wire_wing;

pub use admin_payloads::{
    merge_admin_sections, EstateAdminEntry, EstateAdminPayload, EstateAdminRequest, EstateAdminResult,
    EstateBackendKind, EstateLifecycleRequest,
};
pub use estate_admin::{AdminError, EstateAdmin};
pub use http_read_api::{ControlResponse, HttpReadApi};
pub use manager::{ManagerError, MootManager};
pub use manager_cli::{parse, run, usage, ManagerCommand};
pub use manager_config::ManagerConfig;
pub use new_estate_posture::{NewEstatePosture, NewEstatePostureSource};
pub use resident_host::{ResidentHost, ResidentHostConfig};
pub use status_report::{GroupCount, StatusReport};
