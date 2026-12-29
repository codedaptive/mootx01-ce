//! `VectorStore`: public constructors.

use super::*;

impl VectorStore {
    #[cfg(any(test, feature = "test-support"))]
    pub fn open_with_hnsw_threshold(
        storage: Arc<dyn Storage>,
        hnsw_threshold: u32,
    ) -> Result<Self, SynapseKitError> {
        let schema = Self::schema_declaration();
        storage.open(&schema).map_err(SynapseKitError::SchemaStoreFailed)?;
        Ok(Self::new_internal(
            storage,
            None,
            50_000,
            MIHBandCount::M16,
            DEFERRED_PENDING_LIMIT,
            hnsw_threshold,
        ))
    }

    /// Construct against an already-opened `Storage`, with optional sidecar
    /// persistence and default threshold/band-count parameters.
    ///
    /// Test-only: compiled only for tests and the `test-support` feature. A
    /// directly constructed store is a second store over its storage, which
    /// SPEC § 11 forbids in production; production code calls `shared_for`,
    /// which builds its store with the same defaults.
    ///
    /// - `storage`: A PersistenceKit Storage instance.
    /// - `sidecar_path`: Optional path to a `.vec` packed binary sidecar.
    ///   When supplied, the resident array is loaded from this file on first
    ///   use (one OS read, amortised) and kept in sync on every write. A stale
    ///   or absent sidecar is detected by comparing its live-slot count to the
    ///   table's serving-generation binary-row count; if they disagree the array is rebuilt and the
    ///   sidecar is rewritten. When `None`, the array is built from the table
    ///   on first use and held in memory only.
    ///
    /// Default threshold: 50_000 binary vectors. Default band count: M16
    /// (m ≈ b/log2(n) at 50k → log2(50000) ≈ 15.6, nearest conformance value).
    #[cfg(any(test, feature = "test-support"))]
    pub fn new(storage: Arc<dyn Storage>, sidecar_path: Option<PathBuf>) -> Self {
        Self::new_with_default_tuning(storage, sidecar_path)
    }

    /// The default-tuned store over `storage`: MIH threshold 50_000, band
    /// count M16, the default deferred-flush limit and HNSW threshold. Not
    /// gated: `shared_for` builds every production store through it, and the
    /// test-only `new` delegates here so the two cannot drift apart.
    pub(crate) fn new_with_default_tuning(
        storage: Arc<dyn Storage>,
        sidecar_path: Option<PathBuf>,
    ) -> Self {
        let array_store = sidecar_path.map(|p| ResidentArrayStore::new_binary(p));
        Self::new_internal(storage, array_store, 50_000, MIHBandCount::M16,
                           DEFERRED_PENDING_LIMIT, HNSW_DEFAULT_THRESHOLD)
    }

    /// Derive the conventional resident-array sidecar path for an estate's
    /// storage: a `.vec` file beside the SQLite database
    /// (`<estate>.sqlite` -> `<estate>.vectors.vec`).
    ///
    /// Returns `None` for non-file backends (in-memory, PostgreSQL) where a local
    /// sidecar does not apply — those rebuild the resident array from the table on
    /// each open, which is correct for ephemeral / server-hosted backends. The
    /// `.vec` filename convention lives here in SynapseKit so every caller derives
    /// the same stable path.
    pub fn default_sidecar_path(storage: &Arc<dyn Storage>) -> Option<PathBuf> {
        match &storage.configuration().backend {
            BackendConfiguration::Sqlite { path, .. } => {
                let mut p = PathBuf::from(path);
                p.set_extension("vectors.vec");
                Some(p)
            }
            _ => None,
        }
    }

    /// Construct with an explicit threshold and MIH band count.
    ///
    /// Test-only (tests and the `test-support` feature): lets a test cross
    /// the MIH threshold with a small corpus.
    #[cfg(any(test, feature = "test-support"))]
    pub fn new_with_threshold(
        storage: Arc<dyn Storage>,
        sidecar_path: Option<PathBuf>,
        mih_threshold: u32,
        mih_band_count: MIHBandCount,
    ) -> Self {
        let array_store = sidecar_path.map(|p| ResidentArrayStore::new_binary(p));
        Self::new_internal(storage, array_store, mih_threshold, mih_band_count,
                           DEFERRED_PENDING_LIMIT, HNSW_DEFAULT_THRESHOLD)
    }

    /// Charge `ledger` for this store's float indexes instead of
    /// `ResidentMemoryLedger::shared()`, the one cap for the whole process
    /// (PERSISTENCEKIT_SPEC I-22a). Pass a private ledger only to isolate a
    /// store's accounting, as the admission tests do; a store from
    /// `shared_for` / `open_shared` always charges the shared ledger. The
    /// ledger is `'static` because the shared one is; a test leaks its private
    /// ledger. Float indexes already built were charged on the previous ledger:
    /// they are dropped and released there, and rebuilt on the next query.
    ///
    /// Test-only (tests and the `test-support` feature): it consumes the store
    /// by value, so it applies only to a directly constructed store, never to
    /// the `Arc` that `shared_for` hands out.
    #[cfg(any(test, feature = "test-support"))]
    pub fn with_resident_memory_ledger(self, ledger: &'static ResidentMemoryLedger) -> Self {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        state.float_indices.rebind(ledger);
        // HNSW graphs and live counts are derivative of the float lane and
        // go with it, as in `evict_float_indices`.
        state.hnsw_indices.clear();
        state.live_float_counts.clear();
        drop(state);
        self
    }
}
