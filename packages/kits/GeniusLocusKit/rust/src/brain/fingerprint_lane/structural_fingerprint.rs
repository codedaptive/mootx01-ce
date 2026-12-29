// brain/fingerprint_lane/structural_fingerprint.rs — one drawer's structural
// fingerprint, computed without storage I/O.

use substrate_ml::distillation_pipeline::{DistillationInput, DistillationPipeline};
use substrate_types::fingerprint256::Fingerprint256;

use super::takes_matrix_path;

/// One drawer's structural fingerprint — the pure half of
/// `write_structural_fingerprint`.
///
/// Items with three or more sentences take the intra-item M×|V| reduction
/// with the contract-pinned default extractor and keep its OR-reduced
/// feature fingerprint; shorter items use the `query_fingerprint`
/// construction over the content, the same construction recall probes with.
/// A zero fingerprint means no extracted features. Pure: no storage I/O, no clock.
pub fn structural_fingerprint(drawer_id: &str, content: &str) -> Fingerprint256 {
    // Same segmenter the corpus Chunker uses, so the reduction units are
    // consistent with the dense index.
    let sentences: Vec<String> = eidetic_lib::segmenter::sentences(content);
    if takes_matrix_path(sentences.len()) {
        // memory_timestamps stays None ON PURPOSE: one item's sentences share
        // the item's single timestamp — equal ages make TypedDecayWeighting's
        // weights cancel in the normalizer (wdf ≡ df), so threading the
        // timestamp is a mathematical no-op. The decay branch is live in the
        // CROSS-ITEM path (coordinator::compose_and_distill), which renders
        // through distilled_rendering, not through this pipeline.
        let input = DistillationInput::new(
            sentences,
            None,
            drawer_id.to_string(),
            vec![drawer_id.to_string()],
        );
        DistillationPipeline::run_with_rendering(
            &input,
            DistillationPipeline::default_extractor,
            true,
            None,
        )
        .feature_fingerprint
    } else {
        DistillationPipeline::query_fingerprint(content, DistillationPipeline::default_extractor)
    }
}
