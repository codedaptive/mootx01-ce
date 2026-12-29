use fact_extraction_kit::FactExtractionRequest;
use model_runtime_kit::compile_ahead::CompileAheadQueue;
use model_runtime_kit::mootai_wire::{failure, hosted};
use model_runtime_kit::process_policy;
use model_runtime_kit::protocol::{WorkerRequest, WorkerResponse};
use model_runtime_kit::{ModelComputeUnit, ModelHost, ModelHostError, ModelLoadState, MootAIOperation};

use crate::extractor_model::EXTRACTOR_MODEL;
use crate::onnx_tiny::OnnxTinyEngine;
use crate::tiny_engine::TinyEngine;
use crate::tiny_payload::{extraction_failure, extraction_success, tiny_refusal, ShapedPromptRequest};

#[cfg(test)]
mod tests;

pub fn tiny_extraction_operation(arguments: Vec<String>) -> MootAIOperation {
    MootAIOperation {
        name: "extraction".into(),
        serves: Box::new(|request| request.extraction.is_some() || request.shaped_prompt.is_some()),
        unit: Box::new(|_, host| host.unit_for(EXTRACTOR_MODEL, ModelComputeUnit::Gpu)),
        answer: Box::new(move |request, host| answer(request, host, &arguments)),
    }
}

fn answer(request: &WorkerRequest, host: &ModelHost, arguments: &[String]) -> WorkerResponse {
    if arguments.is_empty() {
        host.record_failure(EXTRACTOR_MODEL, &ModelHostError::NotHosted(EXTRACTOR_MODEL.into()));
        return WorkerResponse { error_code: Some("modelOff".into()),
            ..WorkerResponse::failure(request.request_id, "mootai hosts no NuExtract engine") };
    }
    if host.unit_for(EXTRACTOR_MODEL, ModelComputeUnit::Gpu).is_none() {
        let status = host.load_states().into_iter().find(|s| s.model == EXTRACTOR_MODEL);
        let error = ModelHostError::Unavailable { model: EXTRACTOR_MODEL.into(),
            state: status.as_ref().map_or(ModelLoadState::Off, |s| s.state), reason: status.and_then(|s| s.reason) };
        return failure(request.request_id, EXTRACTOR_MODEL, &error, host);
    }
    let engine = host.hosted_model(EXTRACTOR_MODEL, || {
        TinyEngine::load(arguments, process_policy::engine_refusal_rule(), Some(&CompileAheadQueue::shared()))
    });
    let engine = match engine {
        Ok(engine) => engine,
        Err(error) => return failure(request.request_id, EXTRACTOR_MODEL, &error, host),
    };
    let response = tiny_answer(request, &mut engine.lock());
    if let Some(placement) = engine.take_placement() { host.record_placement(EXTRACTOR_MODEL, hosted(Some(placement))); }
    response
}

fn tiny_answer(request: &WorkerRequest, extractor: &mut OnnxTinyEngine) -> WorkerResponse {
    let id = request.request_id;
    if let Some(refusal) = tiny_refusal(request) {
        return refusal;
    }
    let invalid = |error: String| WorkerResponse { error_code: Some("invalidRequest".into()),
        ..WorkerResponse::failure(id, error) };
    match (request.extraction.as_ref(), request.shaped_prompt.as_ref()) {
        (Some(extraction), None) => match extraction.decode::<FactExtractionRequest>() {
            Ok(extraction) => match extractor.extract(&extraction) {
                Ok(result) => extraction_success(id, &result),
                Err(error) => extraction_failure(id, error),
            },
            Err(error) => invalid(error),
        },
        (None, Some(shaped)) => match shaped.decode::<ShapedPromptRequest>() {
            Ok(shaped) => match extractor.generate_raw(&shaped.prompt, shaped.maximum_input_tokens,
                shaped.deadline_unix_milliseconds) {
                Ok(raw) => WorkerResponse::raw_success(id, raw),
                Err(error) => extraction_failure(id, error),
            },
            Err(error) => invalid(error),
        },
        _ => WorkerResponse::failure(id, "NuExtract worker request must select exactly one operation"),
    }
}
