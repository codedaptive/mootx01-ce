use super::ResidentHost;

impl ResidentHost {
    /// Stop the host: tear down both surfaces (the read API's stop also stops the lane
    /// keep-alive), close the store. Idempotent.
    pub fn stop(&mut self) {
        if let Some(control) = self.control.take() {
            control.stop();
        }
        if let Some(api) = self.api.take() {
            api.stop();
            // Clean-shutdown removal of the §12 port file. Gated on
            // `wrote_port_file`, which start() sets only after its own successful
            // write. The removal does not check the file's contents, so a file
            // another instance wrote over this path after our write is removed too.
            if self.wrote_port_file {
                if let Some(port_file) = &self.config.port_file {
                    let _ = std::fs::remove_file(port_file);
                }
                self.wrote_port_file = false;
            }
        }
        self.manager.lock().unwrap().stop();
    }
}
