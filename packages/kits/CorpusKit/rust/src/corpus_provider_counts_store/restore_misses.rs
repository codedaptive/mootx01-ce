// restore_misses.rs: the restore-miss reads and the one miss predicate the restore shares.

use super::{is_invalidated_counts, CorpusProviderCountsStore, PersistedCounts};
use crate::error::CorpusKitResult;
use std::sync::Arc;

impl CorpusProviderCountsStore {
    /// Whether a restore under this key would miss: `true` exactly when
    /// [`restore_counts_into`](Self::restore_counts_into) would return
    /// `Ok(false)` for a fresh provider whose `serialize_counts()` is
    /// `current_frame`. The three misses are: no counts row under
    /// `(model_id, model_version)`; the empty invalidation sentinel; a counts
    /// frame with the provider's magic and another codec version byte.
    ///
    /// A read only; it writes no marker. A train attempt calls this before its
    /// capability and fold-safe guards so a slot whose counts cannot be restored
    /// is retrained from the corpus (S-158). `current_frame` is the
    /// `serialize_counts()` header of an instance reconstructed from the slot's
    /// factory (fresh) basis blob.
    pub(crate) fn restore_misses(
        &self,
        model_id: &str,
        model_version: &str,
        current_frame: &[u8],
    ) -> CorpusKitResult<bool> {
        self.restore_misses_from(model_id, model_version, current_frame, &self.storage.row_store())
    }

    /// Evaluate the shared restore-miss predicate in the caller's transactional view.
    pub(crate) fn restore_misses_from(
        &self,
        model_id: &str,
        model_version: &str,
        current_frame: &[u8],
        row_store: &Arc<dyn persistence_kit::RowStore>,
    ) -> CorpusKitResult<bool> {
        let persisted = Self::load_from(row_store, model_id, model_version)?;
        Ok(Self::persisted_counts_miss(
            persisted.as_ref(),
            current_frame,
            model_id,
            model_version,
        ))
    }

    /// The single miss predicate behind `restore_misses` and
    /// `restore_counts_into`: no row, the invalidation sentinel, or a stale
    /// codec frame. Decides on the loaded row; decodes nothing.
    pub(super) fn persisted_counts_miss(
        persisted: Option<&PersistedCounts>,
        current_frame: &[u8],
        model_id: &str,
        model_version: &str,
    ) -> bool {
        let Some(persisted) = persisted else {
            return true;
        };
        // Sentinel: the migration writes an empty blob to invalidate stale
        // provider counts while preserving the monotone anchors (doc_count /
        // vocab_size). This must decide before any of the v4/v3/blob restore
        // branches so that surviving v4 term rows (the migration does not delete
        // the term dictionary or payload tables, so those rows can outlive the
        // invalidated blob) cannot cause restore_counts_from_parts to forward the
        // empty header to the provider's BasisReader::expect_magic, which
        // rejects empty slices.
        if is_invalidated_counts(&persisted.counts) {
            return true;
        }
        // Format-version gate: a counts blob written by another codec generation
        // for this provider (same magic, other version byte) cannot be restored —
        // its layout is not the one the provider reads. Treated exactly like the
        // sentinel: "no usable counts, rebuild from the corpus". The corpus-path
        // retrain then re-persists counts in the current format.
        if crate::basis_blob_frame::is_stale_version(&persisted.counts, current_frame) {
            eprintln!(
                "[corpus] counts for {model_id}@{model_version} are format v{}; this build writes v{}. Treating as no counts; the corpus-path retrain rebuilds them.",
                crate::basis_blob_frame::format_version(&persisted.counts).unwrap_or(0),
                crate::basis_blob_frame::format_version(current_frame).unwrap_or(0)
            );
            return true;
        }
        false
    }
}
