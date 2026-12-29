// build_slot.rs: `Corpus::build_slot`, builds one provider slot.

use super::*;

impl Corpus {
    /// Build one `ProviderSlot` from a model config, resolving load-on-open and
    /// capturing the fresh-basis blob. Shared by `open_many` for each element.
    pub(crate) fn build_slot(
        model: EmbeddingModelConfig,
        basis_store: &BasisStore,
        counts_store: &CorpusProviderCountsStore,
    ) -> CorpusKitResult<ProviderSlot> {
        // Build the ProviderHandle. The trainable distributional cases are kept
        // as `Trainable(Box<dyn TrainableEmbeddingBasis>)` — NOT upcast to a
        // plain box — so `reindex`/first-ingest can retrain them in place. The
        // non-trainable cases become `Plain`. Load-on-open (below) may replace a
        // trainable handle with a reconstructed-from-basis one.
        let handle: ProviderHandle = match model {
            EmbeddingModelConfig::Deterministic => {
                ProviderHandle::Plain(Box::new(make_deterministic_provider()))
            }
            // RandomIndexing: the caller built and trained the provider externally.
            // Retain the trainable box (the distributional cases carry a
            // Box<dyn TrainableEmbeddingBasis>) so the trainable
            // capability survives for reindex/first-ingest retrain.
            EmbeddingModelConfig::RandomIndexing { provider } => {
                ProviderHandle::Trainable(provider)
            }
            // Lsa: the caller built and trained the LsaProvider externally (term-
            // document matrix + Jacobi SVD). Retain the trainable box.
            EmbeddingModelConfig::Lsa { provider } => ProviderHandle::Trainable(provider),
            EmbeddingModelConfig::Pretrained { provider } => ProviderHandle::Plain(provider),
        };

        // Capture the FRESH (untrained) basis factory and build the maintained-
        // counts accumulator BEFORE load-on-open: load converts a trainable handle
        // to Plain, so the trainable capability must be harvested here.
        //   - factory blob: captured for EVERY trainable slot so reindex can always retrain from scratch.
        //   - accumulator: a SEPARATE fresh trainable provider (reconstructed from
        //     the factory, retaining trainability), restored from the counts table
        //     if a row exists. Held apart from the serving handle so growing the
        //     maintained vocabulary never desyncs an LSA serving basis.
        let mut fresh_basis_blob: Option<Vec<u8>> = None;
        let mut counts: Option<CountsState> = None;
        if let Some(trainable) = handle.as_trainable() {
            let factory = trainable.serialize_basis();
            let mut accumulator = trainable.reconstruct_trainable_basis(&factory)?;
            let mut document_count = 0usize;
            let mut vocab_anchor = 0usize;
            if let Some(persisted) =
                counts_store.load(trainable.model_id(), trainable.model_version())?
            {
                // restore_counts_into preference order: migration-invalidation
                // sentinel → v4 integer-keyed term pair → v3 text-keyed vocab
                // rows → legacy single blob.
                //
                // Sentinel case (empty blob written by the upgrade migration):
                // restore_counts_into returns Ok(false), leaving the accumulator
                // fresh. The persisted.doc_count / vocab_size anchors are still
                // adopted from the row below (they survive the migration intact).
                // The reindex latch set by the migration then rebuilds the counts
                // on the next open-and-train cycle.
                //
                // Legacy estate case (no term table): the blob is read as-is, and the
                // provider converts it to term rows on its next persist.
                // Nothing transforms data inside the open path.
                counts_store.restore_counts_into(
                    accumulator.as_mut(),
                    trainable.model_id(),
                    trainable.model_version(),
                )?;
                document_count = persisted.document_count;
                vocab_anchor = persisted.vocab_size;
            }
            fresh_basis_blob = Some(factory);
            counts = Some(CountsState {
                accumulator,
                document_count,
                vocab_anchor,
                growth_term_digests: std::collections::BTreeSet::new(),
            });
        }

        let served_basis: Option<PersistedBasis> = match (&fresh_basis_blob, handle.as_trainable()) {
            (Some(factory), Some(trainable)) => {
                match basis_store.load(trainable.model_id(), trainable.model_version())? {
                    Some(persisted)
                        if crate::basis_blob_frame::is_stale_version(&persisted.basis, factory) =>
                    {
                        eprintln!(
                            "[corpus] basis for {}@{} is format v{}; this build writes v{}. Serving the slot untrained until a retrain publishes a current basis.",
                            trainable.model_id(),
                            trainable.model_version(),
                            crate::basis_blob_frame::format_version(&persisted.basis).unwrap_or(0),
                            crate::basis_blob_frame::format_version(factory).unwrap_or(0)
                        );
                        None
                    }
                    other => other,
                }
            }
            _ => None,
        };
        let handle = Self::load_trained_provider(handle, served_basis.as_ref())?;

        // Cache the (stable) provider modelID for `model_id()` without locking.
        let model_id = handle.provider().model_id().to_string();

        // Basis-generation digest: stateless slots use a
        // version-derived constant; trainable slots the digest of the
        // PERSISTED basis blob the slot was reconstructed from (empty string
        // until trained, and empty when the persisted blob was refused for
        // format-version skew — coverage is never written untrained, so the
        // retrain re-covers every row).
        let basis_digest = if fresh_basis_blob.is_some() {
            match &served_basis {
                Some(persisted) => crate::content::content_digest_bytes(&persisted.basis),
                None => String::new(),
            }
        } else {
            format!("stateless@{}", handle.provider().model_version())
        };

        Ok(ProviderSlot {
            handle: Mutex::new(handle),
            fresh_basis_blob,
            counts: Mutex::new(counts),
            model_id,
            basis_digest: Mutex::new(basis_digest),
        })
    }
}
