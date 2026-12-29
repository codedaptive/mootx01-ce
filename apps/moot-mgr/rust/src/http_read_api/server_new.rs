//! `HttpReadApi::new` and `new_with_cap`.

use std::sync::atomic::{AtomicBool, AtomicU16, AtomicUsize};
use std::sync::{Arc, Mutex};

use super::lane_keep_alive;
use super::loopback_conn_gate::{LoopbackConnGate, MAX_LOOPBACK_CONNECTIONS};
use super::server::HttpReadApi;
use crate::estate_admin::EstateAdmin;
use crate::manager::MootManager;
use crate::manager_lane::ManagerLaneClient;

impl HttpReadApi {
    /// Create the read-API server. `port` 0 = OS-assigned (handy for tests).
    pub fn new(
        manager: Arc<Mutex<MootManager>>,
        admin: Arc<Mutex<EstateAdmin>>,
        port: u16,
        control_token: String,
        start_instant_epoch: f64,
    ) -> Self {
        // Read the connection cap from the environment; default to the module constant.
        // Clamped to [1, 1024]. Only `new_with_cap` can pass 0, and there `try_enqueue`
        // sheds every connection, so the server fails closed.
        let max_connections = std::env::var("MOOT_MGR_HTTP_MAX_CONNECTIONS")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(MAX_LOOPBACK_CONNECTIONS)
            .clamp(1, 1024);
        let lane_client = Arc::new(ManagerLaneClient::production());
        HttpReadApi {
            manager,
            admin,
            requested_port: port,
            control_token,
            start_instant_epoch,
            running: Arc::new(AtomicBool::new(false)),
            bound_port: Arc::new(AtomicU16::new(0)),
            accept_thread: Mutex::new(None),
            conn_gate: LoopbackConnGate::new(max_connections),
            open_streams: AtomicUsize::new(0),
            lane_keep_alive: lane_keep_alive::keep_alive_over(&lane_client),
            lane_client,
            #[cfg(test)]
            control_seam: None,
        }
    }

    /// Create the read-API server with an explicit connection cap. Used by
    /// test harnesses that need precise control over the gate capacity without
    /// mutating the process environment.
    #[doc(hidden)]
    pub fn new_with_cap(
        manager: Arc<Mutex<MootManager>>,
        admin: Arc<Mutex<EstateAdmin>>,
        port: u16,
        control_token: String,
        start_instant_epoch: f64,
        max_connections: usize,
    ) -> Self {
        let lane_client = Arc::new(ManagerLaneClient::production());
        HttpReadApi {
            manager,
            admin,
            requested_port: port,
            control_token,
            start_instant_epoch,
            running: Arc::new(AtomicBool::new(false)),
            bound_port: Arc::new(AtomicU16::new(0)),
            accept_thread: Mutex::new(None),
            conn_gate: LoopbackConnGate::new(max_connections),
            open_streams: AtomicUsize::new(0),
            lane_keep_alive: lane_keep_alive::keep_alive_over(&lane_client),
            lane_client,
            #[cfg(test)]
            control_seam: None,
        }
    }
}
