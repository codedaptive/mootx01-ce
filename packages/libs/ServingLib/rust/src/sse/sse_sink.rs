pub trait SseSink {
    fn write_head(&mut self) -> bool;
    fn send_comment(&mut self, text: &str) -> bool;
}
