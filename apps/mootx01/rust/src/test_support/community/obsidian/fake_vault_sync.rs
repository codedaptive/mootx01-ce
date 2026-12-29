//! `FakeVaultSync`: a vault sync that records its starts and stops, and fails
//! its starts while `fail` is set.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use crate::community::obsidian::VaultSync;
use super::sync_event::SyncEvent;

#[derive(Default)]
pub struct FakeVaultSync {
    pub starts: Mutex<Vec<PathBuf>>,
    pub stops: Mutex<usize>,
    pub events: Mutex<Vec<SyncEvent>>,
    pub fail: Mutex<bool>,
}

impl VaultSync for FakeVaultSync {
    fn start(&self, vault: &Path) -> Result<(), String> {
        self.events.lock().unwrap().push(SyncEvent::Start(vault.to_path_buf()));
        self.starts.lock().unwrap().push(vault.to_path_buf());
        if *self.fail.lock().unwrap() { Err("start failed".into()) } else { Ok(()) }
    }

    fn stop(&self) {
        self.events.lock().unwrap().push(SyncEvent::Stop);
        *self.stops.lock().unwrap() += 1;
    }
}
