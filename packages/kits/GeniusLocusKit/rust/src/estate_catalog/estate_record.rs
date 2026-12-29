// EstateRecord: one estate's name, directory, kind and backend, and its file paths.

use std::path::Path;
use std::path::PathBuf;

use super::EstateBackend;
use super::EstateCatalogNames;
use super::EstateRecordKind;
use super::normalize;

/// One estate: its name and the directory that holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateRecord {
    /// The name, one path component.
    pub name: String,
    /// The directory holding every file of the estate. Normalised.
    pub directory: PathBuf,
    /// Registered (in the file) or transient (this invocation only).
    pub kind: EstateRecordKind,
    /// Where the database lives. Transient records are always SQLite: `--db`
    /// names a directory and nothing else.
    pub backend: EstateBackend,
}

impl EstateRecord {
    /// A registered SQLite record.
    pub fn new(name: impl Into<String>, directory: impl AsRef<Path>) -> Self {
        Self::with(name, directory, EstateRecordKind::Registered, EstateBackend::Sqlite)
    }

    /// A record of the given kind and backend.
    pub fn with(
        name: impl Into<String>,
        directory: impl AsRef<Path>,
        kind: EstateRecordKind,
        backend: EstateBackend,
    ) -> Self {
        EstateRecord { name: name.into(), directory: normalize(directory.as_ref()), kind, backend }
    }

    /// The estate's own manifest, `estate.json` (`EstateManifest`).
    pub fn manifest_path(&self) -> PathBuf { self.directory.join(EstateCatalogNames::MANIFEST) }
    /// The process marker written by whichever process is serving the estate.
    pub fn pid_path(&self) -> PathBuf { self.directory.join(EstateCatalogNames::PID) }
    /// The estate database.
    pub fn database_path(&self) -> PathBuf { self.directory.join(EstateCatalogNames::DATABASE) }
    /// SQLite write-ahead log and shared-memory sidecars of the database.
    pub fn database_wal_path(&self) -> PathBuf { self.directory.join(EstateCatalogNames::DATABASE_WAL) }
    pub fn database_shm_path(&self) -> PathBuf { self.directory.join(EstateCatalogNames::DATABASE_SHM) }
    /// The dreaming and encode queue database and its SQLite sidecars.
    pub fn queue_path(&self) -> PathBuf { self.directory.join(EstateCatalogNames::QUEUE) }
    pub fn queue_wal_path(&self) -> PathBuf { self.directory.join(EstateCatalogNames::QUEUE_WAL) }
    pub fn queue_shm_path(&self) -> PathBuf { self.directory.join(EstateCatalogNames::QUEUE_SHM) }
    /// The resident vector arrays (binary fingerprints and float vectors).
    pub fn vectors_path(&self) -> PathBuf { self.directory.join(EstateCatalogNames::VECTORS) }
    /// The encode-drain lease that serialises drainers on this estate.
    pub fn drain_lease_path(&self) -> PathBuf { self.directory.join(EstateCatalogNames::DRAIN_LEASE) }
    /// The pre-manifest plaintext marker, if an older estate still carries it.
    /// Read only by `mootx01 upgrade`, which folds it into the manifest.
    pub fn legacy_encryption_opt_out_path(&self) -> PathBuf {
        self.directory.join(EstateCatalogNames::LEGACY_ENCRYPTION_OPT_OUT)
    }

    /// The `--db <value>` that selects this estate again in another process:
    /// the name for a registered estate, the directory path for a transient
    /// one. Detached children (drain, dream) are launched with this.
    pub fn selector_argument(&self) -> String {
        match self.kind {
            EstateRecordKind::Registered => self.name.clone(),
            EstateRecordKind::Transient => self.directory.to_string_lossy().into_owned(),
        }
    }

    pub fn owned_file_paths(&self) -> Vec<PathBuf> {
        vec![
            self.manifest_path(), self.pid_path(),
            self.database_path(), self.database_wal_path(), self.database_shm_path(),
            self.queue_path(), self.queue_wal_path(), self.queue_shm_path(),
            self.vectors_path(), self.drain_lease_path(),
        ]
    }
}
