use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{atomic::AtomicBool, Mutex};
use std::time::Duration;

use corpus_kit::encoder::{CrossEncoderProfile, EncoderModelSpec};
use corpus_kit_providers::MootAIEncodeChannel;
use model_runtime_kit::mootai_child::MootAIFailure;
use model_runtime_kit::protocol::{EncodeOutput, ScoreOutput, WorkerRequest, WorkerResponse};
use model_runtime_kit::{ModelComputeUnit, ModelLoadState, ModelLoadStatus};

#[derive(Debug, PartialEq)]
pub enum Call {
    Span(PathBuf),
    Pair(PathBuf),
    Exchange { model: Option<String>, start_unit: Option<ModelComputeUnit>, package_id: Option<String>,
        timeout: Duration, answers_work: bool, request: WorkerRequest },
}

#[derive(Default)]
pub struct FakeChannel {
    pub calls: Mutex<Vec<Call>>,
    pub answers: Mutex<VecDeque<Result<WorkerResponse, MootAIFailure>>>,
}

impl FakeChannel {
    pub fn new(answers: Vec<Result<WorkerResponse, MootAIFailure>>) -> Self {
        Self { calls: Mutex::new(Vec::new()), answers: Mutex::new(answers.into()) }
    }
}

impl MootAIEncodeChannel for FakeChannel {
    fn exchange(&self, model: Option<&str>, start_unit: Option<ModelComputeUnit>, package_id: Option<&str>,
        timeout: Duration, answers_work: bool, build: &dyn Fn(u64) -> WorkerRequest, _: &AtomicBool)
        -> Result<(WorkerResponse, u64), MootAIFailure> {
        self.calls.lock().unwrap().push(Call::Exchange {
            model: model.map(str::to_owned), start_unit, package_id: package_id.map(str::to_owned),
            timeout, answers_work, request: build(7),
        });
        self.answers.lock().unwrap().pop_front().unwrap().map(|response| (response, 7))
    }

    fn host_span_encoder(&self, directory: &Path) {
        self.calls.lock().unwrap().push(Call::Span(directory.to_owned()));
    }

    fn host_pair_scorer(&self, directory: &Path) {
        self.calls.lock().unwrap().push(Call::Pair(directory.to_owned()));
    }
}

pub fn spec() -> EncoderModelSpec {
    EncoderModelSpec { model_id: "m".into(), dim: 3, query_prefix: "query: ".into(),
        doc_prefix: "span: ".into(), ..EncoderModelSpec::floor() }
}

pub fn profile() -> CrossEncoderProfile {
    CrossEncoderProfile { model_id: "m".into(), ..CrossEncoderProfile::minilm_l6() }
}

pub fn response(vectors: Option<Vec<Vec<f32>>>, scores: Option<Vec<f32>>,
    load_state: Option<Vec<ModelLoadStatus>>) -> WorkerResponse {
    WorkerResponse { encoding: vectors.map(|vectors| EncodeOutput { vectors }),
        scoring: scores.map(|scores| ScoreOutput { scores }), load_state, ..WorkerResponse::empty(7) }
}

pub fn status(model: &str, state: ModelLoadState, unit: Option<ModelComputeUnit>,
    reason: Option<&str>) -> ModelLoadStatus {
    ModelLoadStatus { model: model.into(), state, unit, reason: reason.map(str::to_owned) }
}
