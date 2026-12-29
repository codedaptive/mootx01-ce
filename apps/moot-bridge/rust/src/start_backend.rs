use crate::backend::RawMcpBackend;
use crate::bridge::BridgeBackend;
use crate::config;
use crate::{backend_initialize_message, check_initialize_reply, initialize_failed, BridgeError};

/// Starts a backend transport and performs its initialize handshake. The backend is
/// usable only once it answers `initialize` with a JSON object that has a `result`
/// member. Any other reply, or no reply, fails the start; the transport is dropped
/// on that path, which stops the backend process.
pub(crate) fn start_backend(name: &str, command: &str, verb_map: config::VerbMap) -> Result<BridgeBackend, BridgeError> {
    let mut transport =
        RawMcpBackend::start(name, command).map_err(|e| BridgeError(e.to_string()))?;
    let reply = transport
        .send_and_receive(&backend_initialize_message())
        .map_err(|e| initialize_failed(name, &e.to_string()))?;
    check_initialize_reply(&reply).map_err(|detail| initialize_failed(name, &detail))?;
    Ok(BridgeBackend {
        transport,
        name: name.to_string(),
        verb_map,
    })
}
