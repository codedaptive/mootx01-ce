//! `EstateCoordinator::compose_and_distill`: D6/D7 composition + distillation shared by the
//! consolidation act and fold-in regeneration.

use super::*;

impl EstateCoordinator {
    /// D6/D7 composition + distillation shared by the consolidation act and
    /// fold-in regeneration.
    pub(super) fn compose_and_distill(
        constituents: &[locus_kit::drawer::Drawer],
        config: &crate::brain::consolidation_cycle::ConsolidationConfig,
        render_limits: context_distill_lib::complete_content::ReferenceExpansionLimits,
    ) -> Option<(String, substrate_types::Fingerprint256)> {
        use crate::brain::fingerprint_lane::takes_matrix_path;
        use substrate_ml::distillation_pipeline::{DistillationInput, DistillationPipeline};

        // Each piece keeps its constituent's event time so sentences can be
        // mapped back to the memory they came from (the pipeline's
        // TypedDecayWeighting branch needs per-sentence timestamps — cross-
        // item clusters are exactly where type-specific decay reweights
        // features; see SUBSTRATEML_SPEC § 5.24.1 TypedDecayWeighting).
        // event_time is epoch MS; the pipeline consumes epoch SECONDS (f64).
        let (pieces, separator): (Vec<(String, f64)>, &str) =
            if constituents.len() > config.large_cluster_fallback {
                (
                    constituents
                        .iter()
                        // Large clusters merge the inline distilled renderings
                        // instead of the full bodies, so the cross-item matrix
                        // never runs over a huge combined text.
                        .map(|c| (
                            crate::hydration_representation::distilled_rendering(&c.content, render_limits),
                            c.event_time as f64 / 1000.0,
                        ))
                        .collect(),
                    "\n",
                )
            } else {
                (
                    constituents
                        .iter()
                        .map(|c| (c.content.clone(), c.event_time as f64 / 1000.0))
                        .collect(),
                    "\n\n",
                )
            };
        let combined: String = pieces
            .iter()
            .map(|p| p.0.as_str())
            .collect::<Vec<_>>()
            .join(separator);
        let sentences: Vec<String> = eidetic_lib::segmenter::sentences(&combined);
        // Per-sentence timestamps by OFFSET mapping — the sentence array is
        // segmented over the JOINED text (segmentation must not change), so
        // each sentence takes the timestamp of the piece its start falls in.
        let sentence_timestamps =
            Self::sentence_timestamps(&sentences, &pieces, separator, &combined);
        let (rendering, fingerprint) = if takes_matrix_path(sentences.len()) {
            let input = DistillationInput::new(
                sentences,
                sentence_timestamps,
                constituents[0].id.clone(),
                constituents.iter().map(|c| c.id.clone()).collect(),
            );
            let output = DistillationPipeline::run_with_rendering(
                &input,
                DistillationPipeline::default_extractor,
                true,
                None,
            );
            let rendering = crate::hydration_representation::distilled_rendering(&combined, render_limits);
            (rendering, output.feature_fingerprint)
        } else {
            (
                crate::hydration_representation::distilled_rendering(&combined, render_limits),
                DistillationPipeline::query_fingerprint(&combined, DistillationPipeline::default_extractor),
            )
        };
        if rendering.is_empty() {
            return None;
        }
        Some((rendering, fingerprint))
    }
}
