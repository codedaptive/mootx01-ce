use super::RawMcpBackend;

impl Drop for RawMcpBackend {
    fn drop(&mut self) {
        self.stop();
    }
}
