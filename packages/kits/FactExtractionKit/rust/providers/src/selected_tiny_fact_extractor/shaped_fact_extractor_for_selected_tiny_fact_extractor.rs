use fact_extraction_kit::*;

use super::stage::Stage;
use super::SelectedTinyFactExtractor;

impl ShapedFactExtractor for SelectedTinyFactExtractor {
    fn selects_templates(&self) -> bool {
        true
    }
    fn shape_capabilities(&self) -> Vec<FactShapeCapability> {
        vec![FactShapeCapability {
            shape_ids: FactShapeCatalog::SHAPES
                .iter()
                .map(|s| s.id.to_string())
                .collect(),
            languages: vec![],
            text_only: true,
            maximum_input_tokens: 6144,
            supported_assertion_kinds: vec![FactAssertionKind::Asserted],
            template_adapter_id: "arctic-selected-tiny-v2".into(),
        }]
    }
    fn extract_shaped(
        &self,
        r: &ShapedFactRequest,
    ) -> Result<ShapedFactResult, FactExtractionError> {
        self.extract_entries(r, None).map(|result| result.expect("every stage runs"))
    }
    /// Runs `requests` stage by stage: each selector pass (one finder member)
    /// over every request, then every routed entry's Tiny generation, then
    /// every stored candidate's judge score, so each model serves the whole
    /// batch before the next model loads (through the runtime manager the next
    /// model's admission unloads the idle previous one once, instead of once
    /// per source). Each answer is kept, keyed by that stage's exact inputs
    /// (the pass and the record's span texts; the prompt and input budget; the
    /// candidate and span), until `end_prefetch`; `extract_shaped` reads them
    /// and calls a model only for what is missing, so a prefetched request's
    /// result is the one it would have had. A stage that fails for a request
    /// stops that request's stage silently; the request then meets the failure
    /// again when it is extracted. A cancelled batch stops before its next
    /// request's stage, so no further model is called. Swift twin:
    /// `SelectedTinyFactExtractor.prefetch`.
    fn prefetch(&self, requests: &[ShapedFactRequest], cancellation: &FactBatchCancellation) {
        self.stages.reset(true);
        let stages = (0..self.selector.find_passes()).map(Stage::Find).chain([Stage::Generate, Stage::Judge]);
        for stage in stages {
            for request in requests {
                if cancellation.is_cancelled() { return; }
                let _ = self.extract_entries(request, Some(stage));
            }
        }
    }
    /// Drops every answer the prefetch kept; later extractions call the
    /// models. The judge lets go of its model (`FactJudge::release_model`): the
    /// next batch needs it last, after its finders and Tiny, so its memory is
    /// theirs until then (otherwise admission would unload the Tiny worker,
    /// the least recently used, to load the finders, and relaunch it).
    fn end_prefetch(&self) {
        self.stages.reset(false);
        if let Some(judge) = &self.judge { judge.release_model(); }
    }
}
