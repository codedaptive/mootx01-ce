use crate::sync_engine_state_store::CorpusSyncEngineKind;
use persistence_kit::Storage;
use std::sync::Arc;

mod storage_impl;

/// `Storage` wrapper that applies the corpus erasure rules (module doc) to every sync-tagged
/// write and forwards everything else to the wrapped storage. The public standalone
/// composition supplies it through `CorpusKitSync::enable`.
pub struct CorpusInboundSyncStorage {
    base: Arc<dyn Storage>,
    enabling: Option<CorpusSyncEngineKind>,
}

impl CorpusInboundSyncStorage {
    /// Wrap `base`, the standalone corpus storage a sync engine applies inbound rows into.
    /// The sync-tagged writes need `base` to hold the chunks and erasure tables (`Corpus::open` declares both).
    pub fn new(base: Arc<dyn Storage>) -> Self {
        CorpusInboundSyncStorage { base, enabling: None }
    }

    pub(crate) fn during_enable(base: Arc<dyn Storage>, kind: CorpusSyncEngineKind) -> Self {
        CorpusInboundSyncStorage { base, enabling: Some(kind) }
    }
}
