use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::protocol::WorkerResponse;

/// The engine's refusal: `error`'s text, with its wire code (`code`), which
/// the client reads back by `FactExtractionError::from_wire`.
pub fn extraction_failure(request_id: u64, error: FactExtractionError) -> WorkerResponse {
    WorkerResponse { error_code: Some(error.code().into()), ..WorkerResponse::failure(request_id, error.to_string()) }
}
