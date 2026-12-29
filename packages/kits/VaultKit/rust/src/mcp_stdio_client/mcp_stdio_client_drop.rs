use super::McpStdioClient;

impl Drop for McpStdioClient {
    fn drop(&mut self) {
        // Best-effort teardown: kill the child and reap it so a dropped client
        // never leaks a server process.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
