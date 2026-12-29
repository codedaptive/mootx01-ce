use std::sync::atomic::AtomicBool;

use fact_extraction_kit::{FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor,
    FactExtractorModelSpec};

use super::MootAINuExtractClient;

impl FactExtractor for MootAINuExtractClient {
    fn spec(&self) -> &FactExtractorModelSpec { &self.spec }

    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        self.extract_cancellable(request, &AtomicBool::new(false))
    }
}
