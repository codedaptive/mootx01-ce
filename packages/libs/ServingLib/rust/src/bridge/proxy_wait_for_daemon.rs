use std::time::Duration;

use super::FrameReply;
use crate::{Logger, ServingProfile};

pub fn proxy_wait_for_daemon(
    endpoint: &str,
    probe: &mut dyn FnMut(&str, &[u8]) -> Result<FrameReply, String>,
    sleep: &mut dyn FnMut(Duration) -> Result<(), String>,
    logger: &dyn Logger,
    profile: &ServingProfile,
) -> bool {
    for attempt in 1..=240 {
        if probe(endpoint, b"{}").is_ok() {
            return true;
        }
        if attempt == 10 {
            logger.log(&format!(
                "{} proxy: daemon not up yet at {} — waiting (large estates take ~30 s to start)",
                profile.product_name, endpoint
            ));
        }
        if attempt < 240 && sleep(Duration::from_millis(500)).is_err() {
            return false;
        }
    }
    logger.log(&format!(
        "{} proxy: daemon not responding at {} after 2 min — is {} running? (start with: {})",
        profile.product_name, endpoint, profile.product_name, profile.daemon_start_command
    ));
    false
}
