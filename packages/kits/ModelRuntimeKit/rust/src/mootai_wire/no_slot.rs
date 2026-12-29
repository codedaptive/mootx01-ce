use crate::protocol::{WorkerRequest, WorkerResponse};
use crate::ModelComputeUnit;

/// The refusal of a request whose chip has no free slot. Swift twin:
/// `MootAIWire.noSlot`.
pub fn no_slot(request: &WorkerRequest, unit: ModelComputeUnit) -> WorkerResponse {
    WorkerResponse { error_code: Some("noSlot".into()),
        ..WorkerResponse::failure(request.request_id, format!("no free slot on the {}", unit.as_str())) }
}
