use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use model_runtime_kit::mootai_child::MootAIFailure;
use model_runtime_kit::protocol::{WorkerRequest, WorkerResponse};
use model_runtime_kit::ModelComputeUnit;

pub trait MootAIEncodeChannel: Send + Sync {
    #[allow(clippy::too_many_arguments)]
    fn exchange(&self, model: Option<&str>, start_unit: Option<ModelComputeUnit>, package_id: Option<&str>,
                timeout: Duration, answers_work: bool, build: &dyn Fn(u64) -> WorkerRequest, cancelled: &AtomicBool)
        -> Result<(WorkerResponse, u64), MootAIFailure>;
    fn host_span_encoder(&self, directory: &Path);
    fn host_pair_scorer(&self, directory: &Path);
}
