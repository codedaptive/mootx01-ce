use std::sync::Arc;

use fact_extraction_kit::contract::{
    FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor,
    FactExtractorModelSpec,
};
use queuekit::StreamId;
use serde_json::Value;

use super::support::{capture, open, spec, NOW, SOURCE};

struct SubdividingFinderDouble {
    spec: FactExtractorModelSpec,
}

impl FactExtractor for SubdividingFinderDouble {
    fn spec(&self) -> &FactExtractorModelSpec {
        &self.spec
    }

    fn extract(&self, _: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        Err(FactExtractionError::NeedsSubdivision("finder requests subdivision".into()))
    }
}

#[test]
fn finder_double_needs_subdivision_halves_to_floor_then_rejects() {
    let (mut coordinator, handle, _) = open();
    coordinator.activate_fact_extractor(
        Arc::new(SubdividingFinderDouble { spec: spec() }), "subdivision", &handle,
    ).unwrap();
    let source_id = capture(&coordinator, &handle, SOURCE);
    let checkpoints = coordinator.centroid_checkpoint_store_for_tests(&handle).unwrap();
    let stream = StreamId("fact-extraction-checkpoints".into());
    let checkpoint = || {
        checkpoints.payloads_with_prefix(&stream, "").unwrap().into_iter()
            .map(|(_, payload)| serde_json::from_slice::<Value>(&payload).unwrap())
            .find(|state| state["sourceId"] == source_id)
            .unwrap()
    };

    for expected in [8192, 4096, 2048, 1024, 512, 256, 128] {
        let report = coordinator.run_fact_extraction_batch(&handle, 1, NOW).unwrap();
        assert_eq!(report.failed_sources, 1, "maximum characters: {expected}");
        assert_eq!(report.rejected_sources, 0, "maximum characters: {expected}");
        let state = checkpoint();
        assert_eq!(state["maximumCharacters"], expected);
        assert_eq!(state["outcome"], "needsSubdivision");
        assert_eq!(state["nextAttemptAt"].as_f64(), Some(0.0));
    }

    let report = coordinator.run_fact_extraction_batch(&handle, 1, NOW).unwrap();
    assert_eq!(report.rejected_sources, 1);
    let state = checkpoint();
    assert_eq!(state["maximumCharacters"], 128);
    assert_eq!(state["outcome"], "rejected");
}
