use super::FrameReply;

pub trait FramePort: Send + Sync {
    fn post_frame(&self, frame: &[u8]) -> Result<FrameReply, String>;
}
