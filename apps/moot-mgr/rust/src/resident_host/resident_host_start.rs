use std::sync::Arc;

use crate::manager::ManagerError;

use super::lock_memory_from_swap::lock_memory_from_swap;
use super::ResidentHost;

mod bind_http_api;
mod settle_directory_key;
mod write_port_file;

impl ResidentHost {
    /// Start the host. R-36, K-2, K-7, R-78 and R-79 are cited here with their rule text; `settle_directory_key` cites R-78 and S-222 again.
    /// R-36 (MOOT_MGR_SPEC §12, Start order): moot-mgr creates the first key for its own estates.
    /// K-2 (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1): nothing at the key path
    /// (file, link, directory or other) is ever deleted, replaced or followed.
    /// K-7 (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1): a key and a backup that are
    /// both unusable make the load return `installKeyUnrecoverable`; the load
    /// creates no first key. The explicit create conditions are below.
    /// R-78 (MOOT_MGR_SPEC §12, Start order): a first install key is minted only into an estates
    /// directory with no encrypted estate.
    /// R-79 (MOOT_MGR_SPEC §12, Start order): an absent key file is restored
    /// from a good backup record, with one stderr line per start.
    ///
    /// The estates-directory install key loads first. Under an encrypted posture, a key
    /// is created only when the load is unrecoverable and nothing is at the key path;
    /// under a plaintext posture (the catalog record named `default` is plaintext, S-222)
    /// the start loads only
    /// and creates none. A key file that is present but unusable fails the start in
    /// both. Then open the store, bring up the read-API and
    /// the gated UDS control channel, and start the read API's lane keep-alive. The binary's main-thread loop (`main.rs`) drives
    /// the retention loop through `run_retention_tick`; this host starts no thread for it.
    ///
    /// Port selection (spec §12): an explicitly requested port binds exactly —
    /// busy fails. The built-in default hunts upward from `http_port` by
    /// retrying the bind on the next candidate (no probe race) up to
    /// `HUNT_RANGE` ports. Whatever port binds is written to the `mgr.port`
    /// file named by `port_file` (production: `default_port_file_path`, in the
    /// configuration directory) and removed on `stop()` when this start wrote it.
    pub fn start(&mut self) -> Result<(), ManagerError> {
        // Keep this resident host's memory (incl. decrypted estate content held
        // in RAM) out of the swap file. Best-effort; encrypted at rest regardless.
        lock_memory_from_swap();
        self.settle_directory_key()?;
        self.manager.lock().unwrap().start()?;

        let api = self.bind_http_api()?;

        let control = crate::control_channel::ControlChannel::new(
            Arc::clone(&api),
            self.config.control_socket_path.clone(),
        );
        control.start().map_err(|e| ManagerError::Storage {
            reason: format!("control channel bind failed: {e}"),
        })?;

        self.write_port_file(&api);

        // The automatic lane check (S-555) starts only once both surfaces are up, so a
        // failed start leaves no polling thread behind.
        api.start_lane_keep_alive();
        self.api = Some(api);
        self.control = Some(control);
        Ok(())
    }
}
