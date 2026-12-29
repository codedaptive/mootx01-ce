// codechi:test rit
use std::sync::Arc;

use fact_extraction_kit::{
    FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor,
    FactExtractorModelSpec, FactShapeCapability, ShapedFactExtractor, ShapedFactRequest, ShapedFactResult,
};
use locus_kit::adjectives::AdjectiveSensitivity;

use super::support::{capture, open, P11DutyExtractor, NOW};

/// A self-selecting extractor (`selects_templates`) that records the batch's
/// prefetch: the duty hands it every owed source's first-chunk request before
/// the per-source loop, the same request the loop then extracts, and ends the
/// prefetch once the loop is done. Swift twin:
/// `P11FactQueryConsumerTests` "a stage-ordered extractor gets the batch's requests first".
struct Prefetching { inner: P11DutyExtractor, log: std::sync::Mutex<Vec<String>> }
impl FactExtractor for Prefetching {
    fn spec(&self) -> &FactExtractorModelSpec { self.inner.spec() }
    fn as_shaped(&self) -> Option<&dyn ShapedFactExtractor> { Some(self) }
    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> { self.inner.extract(request) }
}
impl ShapedFactExtractor for Prefetching {
    fn selects_templates(&self) -> bool { true }
    fn shape_capabilities(&self) -> Vec<FactShapeCapability> { self.inner.shape_capabilities() }
    fn extract_shaped(&self, request: &ShapedFactRequest) -> Result<ShapedFactResult, FactExtractionError> {
        self.log.lock().unwrap().push(format!("extract {}", request.request.source_text));
        self.inner.extract_shaped(request)
    }
    fn prefetch(&self, requests: &[ShapedFactRequest], _cancellation: &fact_extraction_kit::FactBatchCancellation) {
        let mut log = self.log.lock().unwrap();
        for request in requests {
            assert!(request.source_context.as_deref().is_some_and(|context| context.contains("conversation_date")));
            log.push(format!("prefetch {}", request.request.source_text));
        }
    }
    fn end_prefetch(&self) { self.log.lock().unwrap().push("end".into()); }
}

#[test]
fn a_stage_ordered_extractor_gets_the_batchs_requests_first() {
    let (mut kit, handle, _) = open();
    let extractor = Arc::new(Prefetching { inner: P11DutyExtractor::new(), log: Default::default() });
    kit.activate_fact_extractor(extractor.clone(), "prefetch", &handle).unwrap();
    let texts = ["Jacke works at Acme.", "Jacke works at Northstar."];
    for text in texts { capture(&kit, &handle, text, uuid::Uuid::new_v4(), AdjectiveSensitivity::Normal, NOW); }
    let batch = kit.run_fact_extraction_batch(&handle, 2, NOW).unwrap();
    assert_eq!(batch.completed_sources, 2);
    let log = extractor.log.lock().unwrap().clone();
    assert_eq!(log.len(), 5, "{log:?}");
    assert!(log[..2].iter().all(|line| line.starts_with("prefetch ")), "{log:?}");
    assert!(log[2..4].iter().all(|line| line.starts_with("extract ")), "{log:?}");
    assert_eq!(log[4], "end");
    let mut prefetched: Vec<&str> = log[..2].iter().map(|line| &line["prefetch ".len()..]).collect();
    let mut extracted: Vec<&str> = log[2..4].iter().map(|line| &line["extract ".len()..]).collect();
    prefetched.sort(); extracted.sort();
    assert_eq!(prefetched, extracted, "the prefetch is the requests the loop extracts");
}
