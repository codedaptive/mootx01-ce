use super::*;

impl CorpusContentEngine {
    /// Share the engine's existing stores/source with scoped LSA production.
    pub fn scoped_lsa_resources(&self) -> (Arc<dyn Storage>, Arc<VectorStore>, Arc<dyn CorpusContentSource>) {
        (Arc::clone(&self.storage), Arc::clone(&self.vector_store), Arc::clone(&self.source))
    }

    /// Construct the engine over a validated configuration and content
    /// source. In attached mode NO canonical content table is created.
    pub fn open(
        storage: Arc<dyn Storage>,
        configuration: CorpusContentConfiguration,
        source: Arc<dyn CorpusContentSource>,
        models: Vec<EmbeddingModelConfig>,
    ) -> CorpusKitResult<Self> {
        Self::open_with_policy(storage, configuration, source, models, false)
    }

    pub fn open_readonly(
        storage: Arc<dyn Storage>,
        configuration: CorpusContentConfiguration,
        source: Arc<dyn CorpusContentSource>,
        models: Vec<EmbeddingModelConfig>,
    ) -> CorpusKitResult<Self> {
        Self::open_with_policy(storage, configuration, source, models, true)
    }

    /// STANDALONE convenience: construct a whole-content standalone engine
    /// that OWNS its canonical documents (a `CorpusDocumentStore` over the
    /// same storage).
    pub fn standalone_on(
        storage: Arc<dyn Storage>,
        models: Vec<EmbeddingModelConfig>,
    ) -> CorpusKitResult<Self> {
        Self::open_standalone(
            storage,
            CorpusContentConfiguration::new(
                CorpusOperatingMode::Standalone,
                CorpusIndexUnitPolicy::WholeContent,
            )?,
            models,
        )
    }

    /// Standalone SDK convenience with an explicit database-bound token-window
    /// policy. Absent from GLK/MOOTx01 builds.
    #[cfg(feature = "standalone-passages")]
    pub fn standalone_on_with_policy(
        storage: Arc<dyn Storage>,
        index_unit: CorpusIndexUnitPolicy,
        models: Vec<EmbeddingModelConfig>,
    ) -> CorpusKitResult<Self> {
        Self::open_standalone(
            storage,
            CorpusContentConfiguration::new(CorpusOperatingMode::Standalone, index_unit)?,
            models,
        )
    }

    fn open_standalone(
        storage: Arc<dyn Storage>,
        configuration: CorpusContentConfiguration,
        models: Vec<EmbeddingModelConfig>,
    ) -> CorpusKitResult<Self> {
        let store = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
        Self::open(storage, configuration, store as Arc<dyn CorpusContentSource>, models)
    }
}
