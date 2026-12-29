pub trait FrameSink: Send + Sync {
    fn write_frame(&self, frame: &[u8]);
}
