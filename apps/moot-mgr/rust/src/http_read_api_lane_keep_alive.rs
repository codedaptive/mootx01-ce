//! The manager-lane keep-alive on the read API (S-555; MOOT_MGR_SPEC §17 feature 1): the
//! resident host starts it, and `GET /api/lane` serves its cached status. A child module of
//! `http_read_api`, so it reaches the API's private fields.

use std::sync::Arc;

use super::HttpReadApi;
use crate::manager_lane::{LaneConnectionPayload, ManagerLaneClient, ManagerLaneKeepAlive};

/// The production keep-alive, checking with `client.check()`.
pub(super) fn keep_alive_over(client: &Arc<ManagerLaneClient>) -> Arc<ManagerLaneKeepAlive> {
    let client = Arc::clone(client);
    ManagerLaneKeepAlive::production(Box::new(move || client.check()))
}

impl HttpReadApi {
    /// Start the 5-second automatic lane check. The resident host calls this once the API
    /// and the control channel are up; `stop()` stops it.
    pub fn start_lane_keep_alive(&self) {
        self.lane_keep_alive.start();
    }

    /// `GET /api/lane`: 200 with the last cached lane status, or 500 `{"error":"internal"}`
    /// if it cannot be encoded. It never calls the lane client, so a read sends nothing to
    /// the daemon.
    pub fn lane_connection_response(&self) -> (u16, String, Vec<u8>) {
        match LaneConnectionPayload::from_status(&self.lane_keep_alive.latest()).encode() {
            Ok(body) => (200, "application/json".to_owned(), body),
            Err(_) => (500, "application/json".to_owned(), br#"{"error":"internal"}"#.to_vec()),
        }
    }

    /// The API over `client` instead of the production lane client, with the keep-alive
    /// rebuilt over it.
    #[cfg(feature = "test-support")]
    pub fn with_lane_client(mut self, client: ManagerLaneClient) -> Self {
        self.lane_client = Arc::new(client);
        self.lane_keep_alive = keep_alive_over(&self.lane_client);
        self
    }

    /// The API's keep-alive.
    #[cfg(feature = "test-support")]
    pub fn lane_keep_alive(&self) -> Arc<ManagerLaneKeepAlive> {
        Arc::clone(&self.lane_keep_alive)
    }
}
