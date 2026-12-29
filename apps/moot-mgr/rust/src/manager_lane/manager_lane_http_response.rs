//! One reply from the manager lane, as the transport read it.

/// The status, the headers in arrival order, and the body (at most
/// `ManagerLaneReplyCap::LIMIT` bytes). No Debug: the body can carry a session token.
pub struct ManagerLaneHttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl ManagerLaneHttpResponse {
    /// The first header named `name`, compared case-insensitively.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value.as_str())
    }
}
