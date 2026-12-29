use super::{HTTPReadOutcome, HTTPRequest};

impl HTTPRequest {
    pub fn parse_head(head: &[u8]) -> HTTPReadOutcome {
        match Self::parse_head_throwing(head) {
            Ok(request) => HTTPReadOutcome::Request(request),
            Err(_) => HTTPReadOutcome::Refused { status: 400 },
        }
    }
}
