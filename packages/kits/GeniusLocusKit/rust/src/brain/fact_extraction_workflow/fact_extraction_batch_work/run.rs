// `FactExtractionBatchWork::run`, and the stage-ordered prefetch it runs before
// the per-source loop.

use fact_extraction_kit::{next_fact_source_chunk, FactExtractionRequest};
use locus_kit::drawer_operational::ContentKind;

use super::FactExtractionBatchWork;
use crate::brain::fact_extraction_workflow::{stream, work_id, Progress};
use crate::brain::fact_extraction_duty::{source_digest, FactExtractionBatchResult};
use crate::coordinator::GeniusLocusKitError;

impl FactExtractionBatchWork {
    pub fn run(self) -> Result<FactExtractionBatchResult, GeniusLocusKitError> {
        self.retry_undiscarded_results()?;
        let prefetched = self.prefetch_stages();
        let result = self.run_sources();
        if prefetched { if let Some(shaped) = self.extractor.as_shaped() { shaped.end_prefetch(); } }
        result
    }

    /// The batch's work for a stage-ordered extractor, run stage by stage
    /// before the per-source loop (`ShapedFactExtractor::prefetch`): every
    /// source's finders, then every Tiny entry, then every judge score, so each
    /// model finishes the batch before the next one loads, instead of each
    /// source loading all three in turn and evicting the others. The loop then
    /// reads each stage's answer and computes only what the prefetch lacks.
    /// The requests are the ones `route` builds for each source's first chunk.
    ///
    /// Only work this device runs itself is prefetched: none when the batch has
    /// a coordination context or upgrade tickets (another worker may run it),
    /// or when the device is not eligible to run local work now; and per source
    /// none for structural or empty content, or a source whose checkpoint is
    /// already past its first chunk or ready to publish. Returns whether a
    /// prefetch ran (and so must be ended).
    fn prefetch_stages(&self) -> bool {
        let Some(shaped) = self.extractor.as_shaped() else { return false };
        if self.coordination.is_some() || !self.upgrades.is_empty() || !shaped.selects_templates()
            || !self.resource_eligibility().runnable() { return false; }
        let mut requests = Vec::new();
        for drawer in &self.drawers {
            if matches!(drawer.content_kind(), ContentKind::FingerprintOnly | ContentKind::Dataset) || drawer.content.trim().is_empty() {
                continue;
            }
            let digest = source_digest(&drawer.content);
            let resumed = self.checkpoints.read(&work_id(&drawer.id), &stream()).ok().flatten()
                .and_then(|data| serde_json::from_slice::<Progress>(&data).ok())
                .is_some_and(|state| state.source_digest == digest && state.recipe_id == self.recipe_id
                    && (state.ready_to_publish || state.next_start != 0));
            if resumed { continue; }
            let Some(chunk) = next_fact_source_chunk(&drawer.content, 0, 0, self.extractor.spec().maximum_input_characters) else { continue };
            let request = FactExtractionRequest {
                source_id: drawer.id.clone(),
                source_digest: digest,
                source_text: chunk.text.clone(),
                eligible_source_spans: vec![chunk.span.clone()],
                maximum_facts: self.extractor.spec().maximum_facts_per_source,
            };
            if let Ok(shaped_request) = crate::brain::fact_qualification_workflow::shaped_request(&self.estate_id, drawer, &request,
                self.extractor.as_ref(), self.language_hint.as_deref()) {
                requests.push(shaped_request);
            }
        }
        if requests.is_empty() { return false; }
        shaped.prefetch(&requests, &self.cancellation);
        true
    }
}
