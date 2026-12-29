use super::*;

impl DaemonHttp for HookLiveDaemon {
    fn alive(&self, port: u16) -> bool {
        // daemon_client::alive uses a 250ms TCP connect check — fast enough for hook.
        crate::core::daemon_client::alive(port)
    }
    fn post_frame(&self, port: u16, frame: &[u8]) -> io::Result<(u16, Vec<u8>)> {
        hook_post_frame(port, frame)
    }
}
