//! `ManagerLaneClient`'s lane requests: start, finish, ping and the send that maps transport
//! failures. None of them reads or changes the client's state; the actions in
//! `manager_lane_client.rs` and `manager_lane_client_status.rs` decide that.

use base64::{engine::general_purpose::STANDARD, Engine};

use super::check_policy::check_policy;
use super::client_final::client_final;
use super::client_first_bare::client_first_bare;
use super::manager_lane_client::ManagerLaneClient;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_http_request::ManagerLaneHttpRequest;
use super::manager_lane_http_response::ManagerLaneHttpResponse;
use super::manager_lane_keys::ManagerLaneKeys;
use super::manager_lane_transport_error::ManagerLaneTransportError;
use super::manager_lane_wire::ManagerLaneWire;
use super::parse_server_first::parse_server_first;
use super::scram_constants::{GS2_HEADER, NONCE_BYTE_COUNT};
use super::started::Started;
use super::verify_server_final::verify_server_final;

impl ManagerLaneClient {
    /// `count` random bytes. A short answer (the OS generator failed) is `Unavailable`, so
    /// no nonce or salt is ever shorter than the lane requires.
    pub(super) fn random(&self, count: usize) -> Result<Vec<u8>, ManagerLaneError> {
        let bytes = (self.random_bytes)(count);
        if bytes.len() != count {
            return Err(ManagerLaneError::Unavailable);
        }
        Ok(bytes)
    }

    /// Start an exchange and check the server-first message, policy included, before any
    /// proof is computed.
    pub(super) fn start(&self, port: u16) -> Result<Started, ManagerLaneError> {
        let nonce = STANDARD.encode(self.random(NONCE_BYTE_COUNT)?);
        let client_first_bare = client_first_bare("", &nonce);
        let request = ManagerLaneWire::start_request(port, &format!("{GS2_HEADER}{client_first_bare}"));
        let (exchange, server_first) = ManagerLaneWire::parse_start(&self.send(&request)?)?;
        let server_first = parse_server_first(&server_first, &nonce)?;
        check_policy(&server_first)?;
        Ok(Started { exchange, server_first, client_first_bare })
    }

    /// Send the proof and verify the daemon's signature; return the exchange's token.
    pub(super) fn finish(&self, port: u16, started: &Started, keys: &ManagerLaneKeys) -> Result<String, ManagerLaneError> {
        let message = client_final(keys, &started.client_first_bare, &started.server_first);
        let request = ManagerLaneWire::finish_request(port, &started.exchange, &message.message);
        let (server_final, token) = ManagerLaneWire::parse_finish(&self.send(&request)?)?;
        verify_server_final(&server_final, &message.server_signature)?;
        Ok(token)
    }

    pub(super) fn ping(&self, port: u16, token: &str) -> Result<(), ManagerLaneError> {
        ManagerLaneWire::check_ping(&self.send(&ManagerLaneWire::ping_request(port, token))?)
    }

    /// One request; an over-cap reply is `BadResponse`, any other transport failure
    /// `Unreachable`.
    pub(super) fn send(&self, request: &ManagerLaneHttpRequest) -> Result<ManagerLaneHttpResponse, ManagerLaneError> {
        self.transport.send(request).map_err(|error| match error {
            ManagerLaneTransportError::TooLarge => ManagerLaneError::BadResponse,
            ManagerLaneTransportError::Io => ManagerLaneError::Unreachable,
        })
    }
}
