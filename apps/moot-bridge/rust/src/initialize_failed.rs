use crate::BridgeError;

/// The error for a backend whose startup handshake did not succeed.
pub(crate) fn initialize_failed(name: &str, detail: &str) -> BridgeError {
    BridgeError(format!("backend {name} initialize failed: {detail}"))
}
