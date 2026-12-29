//! Sync manifest for RAG content, one per estate. Pairs with SynapseKit's
//! vectors-table sync when both are enabled: chunks and their vectors travel in
//! the same federation zone so they stay join-compatible across devices.

use convergence_kit::{ConflictPolicy, SyncDirection, SyncEngine, SyncManifest, SyncReceipt, SyncedTable};
use crate::{BundleStore, Corpus, CorpusErasureStore, CorpusInboundSyncStorage, CorpusKitError, CorpusKitResult};
use crate::sync_engine_state_store::{bind, Binding, CorpusSyncEngineKind, CorpusSyncEngineStateStore};
use persistence_kit::Storage;
use std::sync::Arc;

pub struct CorpusKitSync;

impl CorpusKitSync {
    pub fn enable(
        engine: &mut dyn SyncEngine,
        kind: CorpusSyncEngineKind,
        manifest: SyncManifest,
        storage: Arc<dyn Storage>,
    ) -> CorpusKitResult<()> {
        crate::open_current_schemas::open_current_schemas(
            storage.as_ref(),
            &[BundleStore::schema_declaration(), CorpusErasureStore::schema_declaration()],
            &[],
        )?;
        let states = CorpusSyncEngineStateStore::open_for_storage(&storage)?;
        states.intent(kind)?;
        let prior = bind(&storage, kind, Some(Binding::Initializing))
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let inbound = Arc::new(CorpusInboundSyncStorage::during_enable(Arc::clone(&storage), kind));
        if let Err(error) = engine.enable(manifest, inbound) {
            bind(&storage, kind, prior).map_err(|e| CorpusKitError::StoreUnavailable(format!("{error}; binding restore: {e}")))?;
            return Err(CorpusKitError::StoreUnavailable(error.to_string()));
        }
        if let Err(error) = states.initialized(kind) {
            let disabled = engine.disable();
            let restored = bind(&storage, kind, prior);
            let mut detail = error.to_string();
            if let Err(disable_error) = disabled { detail.push_str(&format!("; disable failed: {disable_error}")); }
            if let Err(binding_error) = restored { detail.push_str(&format!("; binding restore failed: {binding_error}")); }
            return Err(CorpusKitError::StoreUnavailable(detail));
        }
        bind(&storage, kind, Some(Binding::Ready)).map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }

    /// Run the engine's public pull, then reconcile exactly the covered derived rows.
    /// Return the engine receipt unchanged on success; a cleanup failure propagates.
    /// Per-item deletes require no clock or filing timestamp.
    pub fn pull(engine: &mut dyn SyncEngine, corpus: &Corpus) -> CorpusKitResult<SyncReceipt> {
        let receipt = engine.pull().map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        corpus.reconcile_erasure_derived_state()?;
        Ok(receipt)
    }

    /// Build the standalone corpus SyncManifest for the given zone: two bidirectional,
    /// append-only tables keyed by `id`.
    ///
    /// - `chunks`: content-addressed by id and written once; a duplicate insert is a no-op.
    ///   The expunge scrub (the `BundleStore::scrub_covered` rule) is a local update on each
    ///   device, never admitted as a remote update.
    /// - `corpus_erasures`: one immutable fact per source/stamp pair, written by
    ///   `Corpus::expunge`. It replicates as its own record; the receiving device scrubs the
    ///   chunks it covers through `CorpusInboundSyncStorage`.
    ///
    /// `schema_version` is the synced shape's own version (2: the shape gained
    /// `corpus_erasures`, CONVERGENCEKIT_PLAYGROUND_RULES Rule 8), independent of the store
    /// declarations' versions.
    pub fn manifest(zone_identifier: impl Into<String>) -> SyncManifest {
        SyncManifest::new(
            "CorpusKit",
            2,
            zone_identifier,
            vec![
                SyncedTable::new("chunks", "id")
                    .with_direction(SyncDirection::Bidirectional)
                    .with_conflict_policy(ConflictPolicy::AppendOnly),
                SyncedTable::new("corpus_erasures", "id")
                    .with_direction(SyncDirection::Bidirectional)
                    .with_conflict_policy(ConflictPolicy::AppendOnly),
            ],
        )
    }
}
