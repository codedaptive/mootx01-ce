//! The seam between `ManagerLaneClient` and the network: `TcpManagerLaneTransport` in
//! production, a scripted fake in the unit tests.

use super::manager_lane_http_request::ManagerLaneHttpRequest;
use super::manager_lane_http_response::ManagerLaneHttpResponse;
use super::manager_lane_transport_error::ManagerLaneTransportError;

/// Sends one request and returns its reply. A 3xx reply comes back as the response; no
/// redirect is followed.
pub trait ManagerLaneTransport: Send + Sync {
    fn send(&self, request: &ManagerLaneHttpRequest) -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError>;
}
