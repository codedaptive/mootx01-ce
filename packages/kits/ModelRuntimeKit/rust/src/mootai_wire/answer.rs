use crate::protocol::{EncodeOutput, ScoreOutput, WorkerRequest, WorkerResponse, PROTOCOL_VERSION};
use crate::ModelHost;
use super::classifier_answer::classifier_answer;
use super::failure;

/// The answer to `request`, without slots or load states: `health`, `encode`,
/// `score` and the classifier operations by the wire itself, any other request
/// by the first registered operation that serves it, and none serving it is
/// `modelOff`. Swift twin: `MootAIWire.answer`.
pub fn answer(request: &WorkerRequest, host: &ModelHost) -> WorkerResponse {
    let id = request.request_id;
    if request.protocol_version != PROTOCOL_VERSION {
        return WorkerResponse::failure(id, format!("unsupported mootai protocol {}", request.protocol_version));
    }
    if request.operation_count() != 1 {
        return WorkerResponse::failure(id, "mootai request must select exactly one operation");
    }
    if request.health.is_some() { return WorkerResponse::empty(id); }
    if let Some(encode) = &request.encode {
        return match host.encode(&encode.model, encode.text_kind, &encode.texts) {
            Ok(vectors) => WorkerResponse { encoding: Some(EncodeOutput { vectors }), ..WorkerResponse::empty(id) },
            Err(error) => failure(id, &encode.model, &error, host),
        };
    }
    if let Some(score) = &request.score {
        return match host.score(&score.model, &score.query, &score.passages) {
            Ok(scores) => WorkerResponse { scoring: Some(ScoreOutput { scores }), ..WorkerResponse::empty(id) },
            Err(error) => failure(id, &score.model, &error, host),
        };
    }
    if request.is_classifier_operation() { return classifier_answer(request, host); }
    match host.loaders().operation_for(request) {
        Some(operation) => (operation.answer)(request, host),
        None => WorkerResponse { error_code: Some("modelOff".into()),
            ..WorkerResponse::failure(id, "mootai serves no operation for this request") },
    }
}
