use super::*;

impl EstateCoordinator {
    pub(super) fn wire_substores_mode(
        &mut self,
        handle: &EstateHandle,
        kind: EstateKind,
        backing_storage: Arc<dyn Storage>,
        embedding_models: Vec<EmbeddingModelConfig>,
        now_millis: i64,
        allow_startup_persistence: bool,
    ) -> Result<(), GeniusLocusKitError> {
        if kind == EstateKind::LocusOnly {
            return Ok(());
        }
        crate::estate_format::EstateFormatStore::new(Arc::clone(&backing_storage))
            .require_current()
            .map_err(|error| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: error.to_string(),
            })?;
        if kind == EstateKind::Glk {
            let source_storage = self.storages.get(handle).ok_or(
                GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid })?;
            match (Arc::ptr_eq(source_storage, &backing_storage), allow_startup_persistence) {
                (true, true) => crate::hydration::open_estate_layout(backing_storage.as_ref()),
                (true, false) => crate::hydration::open_frozen_estate_layout(backing_storage.as_ref()),
                (false, true) => crate::hydration::open_backing_layout(backing_storage.as_ref()),
                (false, false) => crate::hydration::open_frozen_backing_layout(backing_storage.as_ref()),
            }
            .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("GLK estate layout open failed: {}", crate::estate_format::open_refusal_text(&e)),
            })?;
        }
        let estate = self
            .estate_for(handle)
            .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("estate lookup for engine wiring failed: {e}"),
            })?
            .clone();
        let config = CorpusContentConfiguration::new(
            CorpusOperatingMode::Attached,
            CorpusIndexUnitPolicy::WholeContent,
        )
        .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
            reason: format!("engine configuration: {e}"),
        })?;
        let content_source = Arc::new(LocusDrawerContentSource::new(estate));
        let corpus = if allow_startup_persistence {
            CorpusContentEngine::open(Arc::clone(&backing_storage), config, content_source, embedding_models)
                .map(|corpus| corpus.with_claim_gate(Arc::new(self.foreground_gate())))
        } else {
            CorpusContentEngine::open_readonly(Arc::clone(&backing_storage), config, content_source, embedding_models)
        }
        .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
            reason: format!("engine open failed for {} estate: {e}", kind.raw_value()),
        })?;
        if allow_startup_persistence {
            corpus.reconcile_configured_providers(now_millis).map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("provider reconciliation failed: {e}"),
            })?;
        }
        let corpus = Arc::new(corpus);
        self.register_corpus(handle, Arc::clone(&corpus))?;
        self.register_corpus_index_state(
            handle,
            Arc::new(corpus_kit::CorpusIndexStateStore::new(Arc::clone(&backing_storage))),
        );
        if kind == EstateKind::Glk {
            self.register_vector_store(handle, corpus.shared_vector_store());
        }
        if allow_startup_persistence {
            if let Err(error) = self.note_container_centroids_born_empty(handle, now_millis) {
                eprintln!("[glk] born-empty centroid token not written: {error}");
            }
            self.wire_corpus_on_encoded(handle);
        }
        if allow_startup_persistence {
            self.apply_provisioned_embedding_provider(handle);
        } else {
            self.apply_existing_provisioned_embedding_provider(handle);
        }
        if allow_startup_persistence {
            corpus.mount_ingest_queue().map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("Corpus::mount_ingest_queue failed: {e}"),
            })?;
        }
        Ok(())
    }
}
