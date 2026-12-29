use crate::{HTTPReadOutcome, HTTPRequest};
use std::os::unix::io::RawFd;

impl HTTPRequest {
    pub fn read(fd: RawFd, max_header_bytes: usize, max_body_bytes: usize) -> Option<HTTPRequest> {
        match Self::read_outcome(fd, max_header_bytes, max_body_bytes) {
            HTTPReadOutcome::Request(request) => Some(request),
            HTTPReadOutcome::Refused { .. } | HTTPReadOutcome::Closed => None,
        }
    }
}
