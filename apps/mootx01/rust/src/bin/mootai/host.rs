//! `host`: the serve host over the kits' loaders.

use std::sync::Arc;

use model_runtime_kit::compile_ahead::CompileAheadQueue;
use model_runtime_kit::{process_policy, ModelHost};

use super::default_threads::default_threads;
use super::loaders::loaders;
use super::options::Options;

pub(super) fn host(options: &Options) -> ModelHost {
    host_on(options, &CompileAheadQueue::shared())
}

pub(super) fn host_on(options: &Options, queue: &Arc<CompileAheadQueue>) -> ModelHost {
    ModelHost::adopt_process_rules(options.gpu_first.iter().cloned());
    ModelHost::adopt_start_unit(options.start_unit);
    process_policy::set_onnx_intra_op_threads(options.threads.unwrap_or_else(default_threads));
    let host = ModelHost::new(loaders(options));
    host.recheck_after_compiles_on(queue);
    host
}
