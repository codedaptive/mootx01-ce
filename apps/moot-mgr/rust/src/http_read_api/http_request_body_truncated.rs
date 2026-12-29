//! `HttpRequest::is_body_truncated`.

use super::http_request::HttpRequest;

impl HttpRequest {
    /// True when the peer declared more body bytes than were read. That happens
    /// when the body was cut short (peer closed, read error or timeout) and when
    /// the declared length is over `MAX_BODY_BYTES`. `request_gate` refuses such a
    /// request 413 before routing.
    pub(super) fn is_body_truncated(&self) -> bool {
        self.content_length > self.body.len()
    }
}
