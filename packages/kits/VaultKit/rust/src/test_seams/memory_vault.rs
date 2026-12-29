//! `MemoryVault`: the in-memory vault, for the integration tests.

use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

use crate::resident::memory_resident_vault_files::MemoryResidentVaultFiles;
use crate::resident::resident_vault_files::ResidentVaultFiles;

/// An in-memory vault a `VaultResidentService` reads and writes through
/// `service_over`. It wraps `MemoryResidentVaultFiles`, to which its methods forward.
pub struct MemoryVault(pub(crate) Arc<MemoryResidentVaultFiles>);

impl MemoryVault {
    /// An empty vault whose root exists.
    pub fn new() -> Self {
        Self(Arc::new(MemoryResidentVaultFiles::new()))
    }

    /// A vault whose root directory does not exist.
    pub fn missing_root() -> Self {
        Self(Arc::new(MemoryResidentVaultFiles::missing_root()))
    }

    /// The vault's root path.
    pub fn vault_path(&self) -> &Path {
        self.0.vault_path()
    }

    /// Write `text` at `relative`, with a modification time later than every
    /// earlier write.
    pub fn put(&self, relative: &str, text: &str) {
        self.0.put(relative, text);
    }

    /// Remove the file at `relative`.
    pub fn remove(&self, relative: &str) {
        self.0.remove(relative);
    }

    /// Set the modification time of the file at `relative`, if it exists.
    pub fn set_time(&self, relative: &str, time: Option<SystemTime>) {
        self.0.set_time(relative, time);
    }

    /// Make reads of the file at `relative` fail, or succeed again.
    pub fn set_unreadable(&self, relative: &str, unreadable: bool) {
        self.0.set_unreadable(relative, unreadable);
    }

    /// Make a service write of the note or folder index at `relative` fail,
    /// or succeed again. Writes earlier in the same call still land, so the
    /// vault is left partly written.
    pub fn set_write_fails(&self, relative: &str, fails: bool) {
        self.0.set_write_fails(relative, fails);
    }

    /// The text of the file at `relative`, if it exists.
    pub fn read(&self, relative: &str) -> Option<String> {
        self.0.read(relative)
    }

    /// The export manifest's bytes, if the vault has one. The manifest is kept
    /// apart from the notes: no note read or snapshot sees it.
    pub fn manifest_bytes(&self) -> Option<Vec<u8>> {
        self.0.manifest_bytes()
    }

    /// Replace the export manifest's bytes, or remove the manifest with `None`.
    pub fn set_manifest_bytes(&self, bytes: Option<&[u8]>) {
        self.0.set_manifest_bytes(bytes);
    }
}

impl Default for MemoryVault {
    fn default() -> Self {
        Self::new()
    }
}
