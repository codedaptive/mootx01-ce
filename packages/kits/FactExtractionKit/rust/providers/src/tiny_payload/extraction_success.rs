use fact_extraction_kit::FactExtractionResponse;
use model_runtime_kit::protocol::{MootAIPayload, WorkerResponse};

/// An extraction's answer: `response` as the `result` payload. A response
/// that does not encode is a failure with that error's text.
pub fn extraction_success(request_id: u64, response: &FactExtractionResponse) -> WorkerResponse {
    match MootAIPayload::encoding(response) {
        Ok(result) => WorkerResponse { result: Some(result), ..WorkerResponse::empty(request_id) },
        Err(error) => WorkerResponse::failure(request_id, error),
    }
}
