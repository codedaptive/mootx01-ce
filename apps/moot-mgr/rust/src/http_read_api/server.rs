//! `HttpReadApi`: the loopback server's state. Named `server.rs`, not `http_read_api.rs`, so the folder module does not repeat its own name (clippy `module_inception`). Its fields are `pub(super)` so the impl files beside it, and the `#[path]` children of `http_read_api`, reach them; nothing outside `http_read_api` does.

use std::sync::atomic::{AtomicBool, AtomicU16, AtomicUsize};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

#[cfg(test)]
use super::control_seam::ControlSeam;
use super::loopback_conn_gate::LoopbackConnGate;
use crate::estate_admin::EstateAdmin;
use crate::manager::MootManager;
use crate::manager_lane::{ManagerLaneClient, ManagerLaneKeepAlive};

/// The loopback HTTP server exposing the read-API and the gated control surface.
/// One instance per resident host.
pub struct HttpReadApi {
    pub(super) manager: Arc<Mutex<MootManager>>,
    /// The admin engine the control surface routes provision/lifecycle verbs to.
    /// Reached ONLY after the gate (Host, Origin and bearer token over HTTP, or
    /// the 0600 UDS).
    pub(super) admin: Arc<Mutex<EstateAdmin>>,
    pub(super) requested_port: u16,
    /// The bearer token required for POST /api/control/* over HTTP. A token
    /// shorter than 16 chars disables the control surface (treated as "no
    /// credential" — see `is_authorized`).
    pub(super) control_token: String,
    /// Process start instant (epoch seconds) for the /api/server uptime.
    pub(super) start_instant_epoch: f64,
    pub(super) running: Arc<AtomicBool>,
    pub(super) bound_port: Arc<AtomicU16>,
    pub(super) accept_thread: Mutex<Option<JoinHandle<()>>>,
    /// Bounded concurrency gate. Limits simultaneous in-flight connections to
    /// `MAX_LOOPBACK_CONNECTIONS` (default 16). Connections beyond the cap are
    /// shed with HTTP 503 + Retry-After before any request parsing runs.
    /// Configurable via `MOOT_MGR_HTTP_MAX_CONNECTIONS` env var.
    pub(super) conn_gate: Arc<LoopbackConnGate>,
    /// The number of SSE live-tail streams open now, capped by `stream_events`.
    pub(super) open_streams: AtomicUsize,
    /// The daemon's manager-lane client the `lane/*` verbs run on. It holds the derived
    /// keys and the current verified session token, bound to its port, in memory for the
    /// host's run; a new host holds nothing.
    pub(super) lane_client: Arc<ManagerLaneClient>,
    /// The automatic lane check over `lane_client.check()` (S-555): started by the
    /// resident host, stopped by `stop()`, and fed each lane verb's check.
    pub(super) lane_keep_alive: Arc<ManagerLaneKeepAlive>,
    /// Test-only hooks on the accepted-request path (see `ControlSeam`). Absent from
    /// every production build, so no production path reads it.
    #[cfg(test)]
    pub(super) control_seam: Option<ControlSeam>,
}
