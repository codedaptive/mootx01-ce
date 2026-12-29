// Shared vector store tests, one subject per child module (declared at the end of this file).
//! One `VectorStore` per storage instance, as seen from CorpusKit's openers.
//!
//! `Corpus` and `CorpusContentEngine` each hold a SynapseKit `VectorStore`
//! over the estate's `vectors` table. A `VectorStore` keeps per-instance
//! in-memory state (generation caches, the open-publish flip guard, and the
//! resident binary and float indexes), so two stores over one storage can
//! disagree about the serving generation. The contract pinned here is that
//! every CorpusKit opener resolves its store through
//! `VectorStore::shared_for(storage, VectorStore::default_sidecar_path(&storage))`,
//! which is keyed on the storage INSTANCE (the address behind the `Arc`):
//!
//!   - a `Corpus` and an engine over one storage hold the same store;
//!   - two engines over one storage hold the same store;
//!   - an `open` and an `open_readonly` over one storage hold the same store;
//!   - two storage instances over one database file hold different stores;
//!   - an opener whose storage already has a live store opened with a
//!     different sidecar is refused with `CorpusKitError::InvalidConfiguration`,
//!     before the opener is returned;
//!   - a `Corpus` and an engine sharing one store each still index and recall
//!     their own content;
//!   - the provider-injecting `Corpus::open_with_provider` test seam (feature
//!     `test-seams`) shares the engine's store over one storage and refuses a
//!     storage whose live store has another sidecar, like `Corpus::open`.
//!
//! Every opener here reads its storage through a real database file. An
//! in-memory backend reports no default sidecar (`default_sidecar_path` is
//! `None`), so the sidecar comparison in `shared_for` would not run and the
//! sidecar-refusal tests would prove nothing.
//!
//! The registry in `shared_for` holds only weak handles, so each test keeps
//! the stores it depends on alive in a named local until the assertions are
//! done.

use corpus_kit::corpus::{Corpus, EmbeddingModelConfig};
use corpus_kit::{
    CorpusContentConfiguration, CorpusContentEngine, CorpusContentSource, CorpusDocumentStore,
    CorpusIndexUnitPolicy, CorpusKitError, CorpusOperatingMode,
};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use synapsekit::VectorStore;
use uuid::Uuid;
use crate::serial::shared_lock;

/// A per-test scratch directory, removed when the test ends (pass or fail).
struct ScratchDir(PathBuf);

impl ScratchDir {
    /// Create a fresh, empty directory under the system temp dir. The UUID
    /// suffix keeps parallel tests from sharing a database file.
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("corpuskit-shared-{tag}-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("scratch dir");
        ScratchDir(dir)
    }

    /// A path inside the scratch directory.
    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// The estate database file used by every test that needs one.
    fn database(&self) -> PathBuf {
        self.file("estate.sqlite3")
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Open a fresh SQLite storage instance over `path`, as estate `estate`.
/// Each call returns a new storage object. Calling it twice with the same
/// path and estate gives two storage instances over one database file.
fn open_sqlite(path: &Path, estate: Uuid) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        estate,
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open sqlite"));
    storage
}

/// The single deterministic embedding model used by every engine in this module's tests.
fn deterministic_models() -> Vec<EmbeddingModelConfig> {
    vec![EmbeddingModelConfig::Deterministic]
}

/// A minimal provider for the `open_with_provider` seam. These tests only open
/// a `Corpus` and compare its store, so no text is embedded through it.
#[cfg(feature = "test-seams")]
struct ZeroProvider;

#[cfg(feature = "test-seams")]
impl synapsekit::EmbeddingProvider for ZeroProvider {
    fn model_id(&self) -> &str {
        "shared-store-zero-v1"
    }

    fn model_version(&self) -> &str {
        "1.0.0"
    }

    fn embed(&self, _text: &str) -> Result<engram_lib::Engram, synapsekit::SynapseKitError> {
        Ok(engram_lib::Engram::ZERO)
    }
}

/// Timestamp passed to every ingest and recall. The engine is deterministic
/// and takes time as an argument, so a fixed value keeps runs reproducible.
const NOW: i64 = 1_700_000_000_000;

mod one_store_per_storage;
mod sidecar_refusal;
