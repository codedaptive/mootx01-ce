use super::FrameRead;

pub trait FrameSource {
    fn next_frame(&mut self) -> std::io::Result<FrameRead>;
}
