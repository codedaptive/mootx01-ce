use crate::http_read_api::HttpReadApi;

use crate::resident_host::ResidentHost;

impl ResidentHost {
    /// §12 port file: record the bound port for status/dashboard discovery.
    /// Written only when the config names a location (`port_file`). A failed
    /// write is logged and start continues without the file. `wrote_port_file`
    /// is set only on success, so stop() removes the file only when this host
    /// wrote it. This write is in place, not atomic: std::fs::write truncates the
    /// file on open, so a write that fails after the open can leave it empty or
    /// partial. The Swift port writes atomically, so a failed write there leaves
    /// the old file intact.
    pub(super) fn write_port_file(&mut self, api: &HttpReadApi) {
        if let Some(port_file) = &self.config.port_file {
            let bound = api.bound_port();
            if let Some(dir) = port_file.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            match std::fs::write(port_file, format!("{bound}\n")) {
                Ok(()) => self.wrote_port_file = true,
                Err(e) => eprintln!(
                    "moot-mgr: cannot write port file {}: {e} (continuing)",
                    port_file.display()
                ),
            }
        }
    }
}
