//! `EstateCoordinator::create_composed_snapshot`: Create a snapshot with composed Merkle
//! attestations from both LocusKit and CorpusKit (content-hash integrity).

use super::*;

impl EstateCoordinator {
    // MARK: - Merkle composition

    /// Create a snapshot with composed Merkle attestations from both
    /// LocusKit and CorpusKit (content-hash
    /// integrity). All attestations land in one atomic snapshot row.
    ///
    /// When no Corpus is registered for the handle, falls back to
    /// LocusKit-only attestations.
    pub fn create_composed_snapshot(
        &self,
        handle: &EstateHandle,
        label: Option<&str>,
        now: i64,
    ) -> Result<locus_kit::merkle_rollup::SnapshotRecord, GeniusLocusKitError> {
        let estate = self.estate_for(handle)?;
        let mut corpus_attestations: Vec<locus_kit::merkle_rollup::SnapshotAttestation> = Vec::new();

        if let Some(corpus) = self.corpus_kits.get(handle) {
            // Per-corpus attestations: one per source document.
            // Propagate errors rather than silencing them — a snapshot that
            // silently omits corpus attestations on a CorpusKit read failure
            // misrepresents the estate's integrity state.
            // Shared-content 1.1: canonical-content integrity is the LocusKit
            // Drawer content root — CorpusKit builds NO second content Merkle
            // hierarchy. The engine attests derived-index COVERAGE instead:
            // per content ID, the canonical (revision, digest) its derived
            // rows reflect.
            let mut coverage = corpus
                .index_coverage_attestations()
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!(
                        "create_composed_snapshot: index_coverage_attestations failed: {}",
                        e
                    ),
                })?;
            coverage.sort_by(|a, b| a.0.cmp(&b.0));
            for (content_id, _revision, digest) in &coverage {
                corpus_attestations.push(locus_kit::merkle_rollup::SnapshotAttestation {
                    snapshot_id: locus_kit::merkle_rollup::SnapshotId::new(""),
                    subject_kind: "corpus_index".to_string(),
                    subject_id: content_id.clone(),
                    merkle_root: digest.clone(),
                    key_version: None,
                });
            }
            // Global coverage attestation: one digest over the sorted rows.
            let folded = coverage
                .iter()
                .map(|(id, revision, digest)| format!("{id}:{revision}:{digest}"))
                .collect::<Vec<_>>()
                .join("\n");
            corpus_attestations.push(locus_kit::merkle_rollup::SnapshotAttestation {
                snapshot_id: locus_kit::merkle_rollup::SnapshotId::new(""),
                subject_kind: "corpus_index_global".to_string(),
                subject_id: Uuid::from_bytes(handle.estate_uuid).to_string(),
                merkle_root: corpus_kit::content_digest(&folded),
                key_version: None,
            });
        }

        estate
            .create_snapshot(label, now, &corpus_attestations)
            .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure { reason: e.to_string() })
    }
}
