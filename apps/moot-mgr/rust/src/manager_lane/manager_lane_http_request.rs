//! One request to the manager lane on 127.0.0.1, built by `ManagerLaneWire`.

/// A POST to `127.0.0.1:<port><path>`. No Debug: the headers can carry a bearer token.
pub struct ManagerLaneHttpRequest {
    pub port: u16,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}
