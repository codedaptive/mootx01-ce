use std::collections::HashMap;

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HTTPRequest {
    pub method: String,
    pub path: String,
    pub query: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
    pub content_length: i64,
}

impl HTTPRequest {
    pub const HEADER_OWS: [char; 2] = [' ', '\t'];
    pub const DEFAULT_MAX_HEADER_BYTES: usize = 64 * 1024;
    pub const DEFAULT_MAX_BODY_BYTES: usize = 64 * 1024;

    pub fn new(
        method: String,
        path: String,
        query: String,
        headers: HashMap<String, String>,
        body: Vec<u8>,
        content_length: i64,
    ) -> HTTPRequest {
        HTTPRequest {
            method,
            path,
            query,
            headers,
            body,
            content_length,
        }
    }

    pub fn is_body_truncated(&self) -> bool {
        i64::try_from(self.body.len()).is_ok_and(|held| self.content_length > held)
    }

    pub fn origin(&self) -> Option<&str> {
        self.headers.get("origin").map(String::as_str)
    }

    pub fn wants_event_stream(&self) -> bool {
        self.headers
            .get("accept")
            .is_some_and(|accept| accept.contains("text/event-stream"))
            || self.query.split('&').any(|param| param == "stream=1")
    }
}
