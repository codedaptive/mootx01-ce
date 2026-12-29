use std::sync::Arc;
use crate::compile_ahead::{self, Captured, CompileAheadQueue};
use crate::process_policy::EngineRefusalRule;
use crate::{BackendLoader, ModelHostError, ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure, WalkFailure};
use super::backend_loader::{compiling_ahead, failed_by_name};
use super::engine_refused_by_rule;

pub(super) enum WalkLoss<E> {
    Asset(RuntimeFailure),
    Walk(WalkFailure<E>),
}

pub fn walk_backend_loader<E: std::fmt::Display + 'static>(label: &'static str, rule: EngineRefusalRule,
    load: impl Fn(&ModelPackageDescriptor, Option<&str>) -> Result<Box<dyn ModelRuntimeBackend>, WalkFailure<E>>
    + Send + Sync + 'static) -> BackendLoader {
    walk_backend_loader_on(label, rule, load, CompileAheadQueue::shared())
}

pub(crate) fn walk_backend_loader_on<E: std::fmt::Display + 'static>(label: &'static str, rule: EngineRefusalRule,
    load: impl Fn(&ModelPackageDescriptor, Option<&str>) -> Result<Box<dyn ModelRuntimeBackend>, WalkFailure<E>>
    + Send + Sync + 'static, queue: Arc<CompileAheadQueue>) -> BackendLoader {
    compiling_ahead(Arc::new(move |descriptor: &ModelPackageDescriptor, judge: Option<&str>|
        load(descriptor, judge).map_err(WalkLoss::Walk)),
        Arc::new(move |model: &str, captured: Captured, lost: WalkLoss<E>| match (lost, captured.waiting.clone()) {
            (WalkLoss::Asset(failure), _) => compile_ahead::host_error_for_captured(model, captured, failure, failed_by_name),
            (WalkLoss::Walk(_), Some(waiting)) => compile_ahead::waiting_on_compile_ahead(model, &waiting.reason),
            (WalkLoss::Walk(walk), None) => crate::host_error_for_walk(walk, |reason|
                engine_refused_by_rule(label, rule).unwrap_or(ModelHostError::Failed(reason))),
        }), queue)
}
