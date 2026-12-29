use super::*;

impl DaemonHttp for LiveDaemon {
    fn alive(&self, port: u16) -> bool {
        crate::core::daemon_client::alive(port)
    }
    fn post_frame(&self, port: u16, frame: &[u8]) -> io::Result<(u16, Vec<u8>)> {
        crate::core::daemon_client::post_frame(port, frame)
    }
}
