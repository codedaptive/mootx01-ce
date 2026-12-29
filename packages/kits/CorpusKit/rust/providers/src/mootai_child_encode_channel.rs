use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use model_runtime_kit::mootai_child::{MootAIChild, MootAIFailure};
use model_runtime_kit::protocol::{WorkerRequest, WorkerResponse};
use model_runtime_kit::ModelComputeUnit;

use crate::MootAIEncodeChannel;

impl MootAIEncodeChannel for MootAIChild {
    fn exchange(&self, model: Option<&str>, start_unit: Option<ModelComputeUnit>, package_id: Option<&str>,
                timeout: Duration, answers_work: bool, build: &dyn Fn(u64) -> WorkerRequest, cancelled: &AtomicBool)
        -> Result<(WorkerResponse, u64), MootAIFailure> {
        self.exchange_on_unit(model, start_unit, package_id, timeout, answers_work, build, cancelled)
    }

    fn host_span_encoder(&self, directory: &Path) {
        self.host(|hosting| hosting.span_encoder = Some(directory.to_owned()));
    }

    fn host_pair_scorer(&self, directory: &Path) {
        self.host(|hosting| hosting.pair_scorer = Some(directory.to_owned()));
    }
}
