use std::sync::atomic::AtomicBool;

use uuid::Uuid;

use crate::protocol::{ClassifierOutput, ClassifierScore, GenerationOutput, WorkerRequest, WorkerResponse};
use crate::{ClassificationRequest, ModelRuntimeBackend, RuntimeFailure, RuntimeLabel, StructuredGenerationRequest};

/// A `generate` or `classify` request answered by `backend` (the package's
/// loaded backend), with the manager's checks of an in-process answer.
/// `mootai` runs these on the backend its host lends (`mootai_wire`). Swift
/// twin: the run half of `CoreAIClassifierWorkerLoop.answer`.
pub fn run_on_backend(request: &WorkerRequest, backend: &mut dyn ModelRuntimeBackend) -> WorkerResponse {
    let id = request.request_id;
    if let Some(generate) = &request.generate {
        let runtime_request = StructuredGenerationRequest { request_id: Uuid::new_v4(),
            rendered_input: generate.rendered_input.clone().into_bytes(),
            maximum_output_tokens: generate.maximum_output_tokens, deadline_millis: generate.deadline_unix_milliseconds };
        return match backend.generate(&runtime_request, &AtomicBool::new(false)) {
            // The wire carries text: output that is not UTF-8 is malformed, as in Swift.
            Ok(output) => match String::from_utf8(output.bytes) {
                Ok(text) => WorkerResponse::generation(id, GenerationOutput { text, stop_reason: output.stop_reason,
                    input_tokens: output.input_tokens, output_tokens: output.output_tokens }),
                Err(_) => WorkerResponse::runtime_failure(id, &RuntimeFailure::MalformedOutput),
            },
            Err(failure) => WorkerResponse::runtime_failure(id, &failure),
        };
    }
    let Some(classify) = &request.classify else {
        return WorkerResponse::failure(id, "the classifier worker serves no extraction or shaped prompt");
    };
    let runtime_request = ClassificationRequest { request_id: Uuid::new_v4(), text: classify.text.clone(),
        labels: classify.labels.iter().map(|label| RuntimeLabel { id: label.id.clone(), text: label.text.clone() }).collect(),
        multi_label: classify.multi_label, task_recipe: classify.task_recipe.clone(), limit: classify.limit,
        deadline_millis: classify.deadline_unix_milliseconds };
    match backend.classify(&runtime_request, &AtomicBool::new(false)) {
        // The manager's own checks of an in-process answer: the request's identity and finite scores (JSON
        // carries no NaN or infinity, so one could not cross the wire anyway).
        Ok(output) if output.request_id != runtime_request.request_id || output.scores.iter().any(|score| !score.value.is_finite()) =>
            WorkerResponse::runtime_failure(id, &RuntimeFailure::InferenceFailed),
        Ok(output) => WorkerResponse::classification(id, ClassifierOutput {
            scores: output.scores.into_iter().map(|score| ClassifierScore { label_id: score.label_id, value: score.value }).collect(),
            covered_labels: output.covered_labels, truncated: output.truncated }),
        Err(failure) => WorkerResponse::runtime_failure(id, &failure),
    }
}
