//! `MemoryResidentVaultFiles`: an in-memory vault for the resident service's
//! tests (test builds and `test-seams` only). Its `ResidentVaultFiles` impl
//! lives in the child module `resident_vault_files_impl`.
//! The export manifest is a separate byte slot, never a note or a snapshot path.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::error::VaultKitError;

mod resident_vault_files_impl;

#[derive(Default)]
struct State {
    files: HashMap<String, (String, Option<SystemTime>)>,
    unreadable: HashSet<String>,
    write_fails: HashSet<String>,
    manifest: Option<Vec<u8>>,
    counter: u64,
}

pub(crate) struct MemoryResidentVaultFiles {
    root: PathBuf,
    root_exists: bool,
    state: Mutex<State>,
}

impl MemoryResidentVaultFiles {
    pub(crate) fn new() -> Self {
        Self {
            // Nothing reads this root from disk: it only names the vault and
            // anchors the containment checks, so every in-memory vault shares it.
            root: PathBuf::from("/memory-vault"),
            root_exists: true,
            state: Mutex::new(State::default()),
        }
    }

    pub(crate) fn missing_root() -> Self {
        Self { root_exists: false, ..Self::new() }
    }

    pub(crate) fn put(&self, relative: &str, text: &str) {
        let mut state = self.state.lock().unwrap();
        state.counter += 1;
        let time = UNIX_EPOCH + Duration::from_secs(1_000_000 + state.counter);
        state.files.insert(relative.to_owned(), (text.to_owned(), Some(time)));
    }

    pub(crate) fn remove(&self, relative: &str) {
        let mut state = self.state.lock().unwrap();
        state.files.remove(relative);
        state.unreadable.remove(relative);
    }

    pub(crate) fn set_time(&self, relative: &str, time: Option<SystemTime>) {
        if let Some(file) = self.state.lock().unwrap().files.get_mut(relative) {
            file.1 = time;
        }
    }

    pub(crate) fn set_unreadable(&self, relative: &str, unreadable: bool) {
        let mut state = self.state.lock().unwrap();
        if unreadable { state.unreadable.insert(relative.to_owned()); }
        else { state.unreadable.remove(relative); }
    }

    pub(crate) fn read(&self, relative: &str) -> Option<String> {
        self.state.lock().unwrap().files.get(relative).map(|file| file.0.clone())
    }

    pub(crate) fn set_write_fails(&self, relative: &str, fails: bool) {
        let mut state = self.state.lock().unwrap();
        if fails { state.write_fails.insert(relative.to_owned()); }
        else { state.write_fails.remove(relative); }
    }

    pub(crate) fn manifest_bytes(&self) -> Option<Vec<u8>> {
        self.state.lock().unwrap().manifest.clone()
    }

    pub(crate) fn set_manifest_bytes(&self, bytes: Option<&[u8]>) {
        self.state.lock().unwrap().manifest = bytes.map(<[u8]>::to_vec);
    }

    /// Write `text` at `relative`, or fail when its write is set to fail.
    fn write_file(&self, relative: &str, text: &str) -> Result<(), VaultKitError> {
        if self.state.lock().unwrap().write_fails.contains(relative) {
            return Err(VaultKitError::Io(std::io::Error::from(std::io::ErrorKind::PermissionDenied)));
        }
        self.put(relative, text);
        Ok(())
    }
}
