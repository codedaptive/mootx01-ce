//! `VaultExportManifest` on disk: reading `.moot/export-manifest.json` and
//! merging stamps into it, as Swift's `VaultExportManifest+Disk` does. Helpers
//! are in `lstat_type`, `ensure_contained_directory`, `existing_bytes`,
//! `io_error`, `export_manifest_disk_lock` (unix), `with_merge_lock` and
//! `windows_merge_lock_api` (Windows) and `export_manifest_disk_replace`.

use crate::ensure_contained_directory::ensure_contained_directory;
use crate::error::VaultKitError;
use crate::existing_bytes::existing_bytes;
use crate::lstat_type::lstat_type;
use crate::vault_export_manifest::VaultExportManifest;
use crate::vault_export_manifest_entry::VaultExportManifestEntry;
use std::collections::BTreeMap;
use std::path::Path;

/// Serializes merges inside this process; `flock` (unix) or `LockFileEx`
/// (Windows) on the lock file serializes them across processes.
#[cfg(any(unix, windows))]
static MERGE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

impl VaultExportManifest {
    /// The manifest at `vault_path/.moot/export-manifest.json`, or `None` when
    /// there is none. `AdapterError` when `.moot` is not a directory inside the
    /// vault after symlink resolution, when the manifest path is a symbolic link
    /// (live or broken) or not a regular file, or when it does not decode.
    pub fn read(vault_path: &Path) -> Result<Option<Self>, VaultKitError> {
        let moot = vault_path.join(".moot");
        if lstat_type(&moot)?.is_none() {
            return Ok(None);
        }
        ensure_contained_directory(&moot, vault_path)?;
        existing_bytes(&moot.join("export-manifest.json"))?.map(|bytes| Self::decode(&bytes)).transpose()
    }

    /// Apply `stamps` to the vault's manifest on disk, as `merging` does, and
    /// return the manifest written.
    ///
    /// Creates `.moot` (mode 0755) when absent and refuses one that resolves
    /// outside the vault. An in-process lock and `flock(LOCK_EX)` on
    /// `.moot/export-manifest.json.lock` are held across the read, the merge and
    /// the write. A symbolic link at the manifest path, an existing manifest that
    /// does not decode, or one newer than `SCHEMA_VERSION` is refused and the
    /// file is left untouched. The new bytes go to a fresh temporary file in
    /// `.moot`, are synced to disk, then renamed over the manifest. Every failure
    /// is `VaultKitError::AdapterError`.
    #[cfg(unix)]
    pub fn merge(
        stamps: &BTreeMap<String, VaultExportManifestEntry>,
        stamped_at_epoch_seconds: i64,
        vault_path: &Path,
    ) -> Result<Self, VaultKitError> {
        use crate::io_error::io_error;
        use std::os::unix::fs::DirBuilderExt;
        let moot = vault_path.join(".moot");
        if let Err(error) = std::fs::DirBuilder::new().mode(0o755).create(&moot) {
            if error.kind() != std::io::ErrorKind::AlreadyExists {
                return Err(io_error("Cannot create .moot", &error));
            }
        }
        ensure_contained_directory(&moot, vault_path)?;
        let manifest_path = moot.join("export-manifest.json");
        // A poisoned lock guards no data, so a panic in another merge leaves nothing to repair.
        let _in_process = MERGE_LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let _across_processes =
            crate::export_manifest_disk_lock::lock_exclusive(&moot.join("export-manifest.json.lock"))?;
        let merged = Self::merge_base(existing_bytes(&manifest_path)?.as_deref())?
            .merging(stamps, stamped_at_epoch_seconds);
        crate::export_manifest_disk_replace::replace(&manifest_path, &merged.encoded(), &moot)?;
        Ok(merged)
    }

    /// Apply `stamps` to the vault's manifest on disk, as `merging` does, and
    /// return the manifest written: the unix contract, on Windows.
    ///
    /// Creates `.moot` when absent and refuses one that resolves outside the
    /// vault. An in-process lock and `LockFileEx` (exclusive, waiting) on
    /// `.moot/export-manifest.json.lock` are held across the read, the merge and
    /// the write. The lock file, the manifest and the temporary file are opened
    /// without following a final link; a linked lock file is refused with
    /// unix's text, "Cannot open the export manifest lock: Too many levels of
    /// symbolic links", and nothing is written. A link at the manifest path, an
    /// existing manifest that does not decode, or one newer than
    /// `SCHEMA_VERSION` is refused and the file is left untouched. The new bytes
    /// go to a fresh temporary file in `.moot`, are synced to disk, then renamed
    /// over the manifest. Every failure is `VaultKitError::AdapterError`.
    #[cfg(windows)]
    pub fn merge(
        stamps: &BTreeMap<String, VaultExportManifestEntry>,
        stamped_at_epoch_seconds: i64,
        vault_path: &Path,
    ) -> Result<Self, VaultKitError> {
        use crate::windows_merge_lock_api::WindowsMergeLockApi;
        use crate::with_merge_lock::with_merge_lock;
        let moot = vault_path.join(".moot");
        if let Err(error) = std::fs::create_dir(&moot) {
            if error.kind() != std::io::ErrorKind::AlreadyExists {
                return Err(crate::io_error::io_error("Cannot create .moot", &error));
            }
        }
        ensure_contained_directory(&moot, vault_path)?;
        let manifest_path = moot.join("export-manifest.json");
        // A poisoned lock guards no data, so a panic in another merge leaves nothing to repair.
        let _in_process = MERGE_LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        with_merge_lock(&WindowsMergeLockApi, &moot.join("export-manifest.json.lock"), || {
            let merged = Self::merge_base(existing_bytes(&manifest_path)?.as_deref())?
                .merging(stamps, stamped_at_epoch_seconds);
            crate::export_manifest_disk_replace::replace(&manifest_path, &merged.encoded(), &moot)?;
            Ok(merged)
        })
    }

    /// Refuses on this platform and writes nothing: the merge needs an exclusive
    /// file lock and a no-follow open, which this build does not provide.
    #[cfg(not(any(unix, windows)))]
    pub fn merge(
        _stamps: &BTreeMap<String, VaultExportManifestEntry>,
        _stamped_at_epoch_seconds: i64,
        _vault_path: &Path,
    ) -> Result<Self, VaultKitError> {
        Err(VaultKitError::AdapterError(
            "The export manifest merge needs an exclusive file lock and a no-follow open, which this platform build does not provide"
                .to_owned(),
        ))
    }
}
