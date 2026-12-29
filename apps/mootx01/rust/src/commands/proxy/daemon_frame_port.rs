use std::sync::Arc;

use serving_lib::{FramePort, FrameReply, Logger};

use crate::core::daemon_client;

pub(super) struct DaemonFramePort {
    pub(super) port: u16,
    pub(super) logger: Arc<dyn Logger>,
}

impl FramePort for DaemonFramePort {
    fn post_frame(&self, frame: &[u8]) -> Result<FrameReply, String> {
        match daemon_client::post_frame(self.port, frame) {
            Ok((status, body)) => Ok(FrameReply { status: Some(status), body }),
            Err(error) => {
                self.logger.log(&format!("mootx01 proxy: daemon request failed: {error}"));
                Err(error.to_string())
            }
        }
    }
}
