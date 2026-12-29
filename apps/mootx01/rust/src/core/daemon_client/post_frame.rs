use std::time::Duration;

use super::post_frame_within;

const FORWARD_READ_TIMEOUT: Duration = Duration::from_secs(3600);

pub fn post_frame(port: u16, frame: &[u8]) -> std::io::Result<(u16, Vec<u8>)> {
    post_frame_within(port, frame, FORWARD_READ_TIMEOUT)
}

#[cfg(test)]
#[path = "post_frame_tests.rs"]
mod tests;
