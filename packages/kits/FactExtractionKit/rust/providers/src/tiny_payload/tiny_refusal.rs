use model_runtime_kit::protocol::{WorkerRequest, WorkerResponse, PROTOCOL_VERSION};

use super::ShapedPromptRequest;

/// The Tiny's refusal of a request it does not serve, in Swift's order and
/// words: another protocol version, no operation or more than one, a
/// classifier operation, a `mootai` model operation, a shaped prompt that does
/// not decode, is empty or has a zero bound; none for a request it serves.
pub fn tiny_refusal(request: &WorkerRequest) -> Option<WorkerResponse> {
    let id = request.request_id;
    if request.protocol_version != PROTOCOL_VERSION {
        return Some(WorkerResponse::failure(id, format!("unsupported NuExtract worker protocol {}", request.protocol_version)));
    }
    if request.operation_count() != 1 {
        return Some(WorkerResponse::failure(id, "NuExtract worker request must select exactly one operation"));
    }
    if request.is_classifier_operation() {
        return Some(WorkerResponse::failure(id, "the NuExtract worker serves no classifier operation"));
    }
    if request.is_model_operation() {
        return Some(WorkerResponse::failure(id, "the NuExtract worker serves no encode, score or health operation"));
    }
    let shaped = request.shaped_prompt.as_ref()?.decode::<ShapedPromptRequest>();
    let invalid = |message: String| Some(WorkerResponse { error_code: Some("invalidRequest".into()),
        ..WorkerResponse::failure(id, message) });
    match shaped {
        Err(error) => invalid(error),
        Ok(shaped) if shaped.prompt.is_empty() || shaped.maximum_input_tokens == 0 || shaped.maximum_chunks == 0
            || shaped.maximum_facts == 0 => invalid("empty shaped prompt or work bound".into()),
        Ok(_) => None,
    }
}
