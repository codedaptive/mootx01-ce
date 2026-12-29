use std::sync::Arc;
use crate::compile_ahead::{self, Captured, CompileAheadQueue};
use crate::protocol::runtime_failure_name;
use crate::{BackendLoader, ModelHostError, ModelHostLoaders, ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure};
use super::host_load::host_load;

pub(super) type Load<F> = dyn Fn(&ModelPackageDescriptor, Option<&str>) -> Result<Box<dyn ModelRuntimeBackend>, F> + Send + Sync;
pub(super) type Failure<F> = dyn Fn(&str, Captured, F) -> ModelHostError + Send + Sync;

pub fn backend_loader(load: impl Fn(&ModelPackageDescriptor, Option<&str>) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure>
    + Send + Sync + 'static) -> BackendLoader {
    backend_loader_on(load, CompileAheadQueue::shared())
}

pub fn backend_loader_on(load: impl Fn(&ModelPackageDescriptor, Option<&str>) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure>
    + Send + Sync + 'static, queue: Arc<CompileAheadQueue>) -> BackendLoader {
    compiling_ahead(Arc::new(load), Arc::new(|model: &str, captured: Captured, lost: RuntimeFailure|
        compile_ahead::host_error_for_captured(model, captured, lost, failed_by_name)), queue)
}

pub(super) fn failed_by_name(failure: RuntimeFailure) -> ModelHostError {
    ModelHostError::Failed(runtime_failure_name(&failure).into())
}

pub(super) fn compiling_ahead<F: From<RuntimeFailure> + 'static>(load: Arc<Load<F>>, failure: Arc<Failure<F>>,
                                                                 queue: Arc<CompileAheadQueue>) -> BackendLoader {
    Box::new(move |descriptor, judge_template_sha256| {
        let (again, lost_to, on, owned, judge) = (Arc::clone(&load), Arc::clone(&failure), Arc::clone(&queue),
            descriptor.clone(), judge_template_sha256.map(String::from));
        let (loaded, captured) = compile_ahead::load_at_use(&descriptor.package_id, &queue,
            || host_load(descriptor, judge_template_sha256, load.as_ref()), move |_, unit| {
                let loaders = ModelHostLoaders {
                    backends: Some(compiling_ahead(Arc::clone(&again), Arc::clone(&lost_to), Arc::clone(&on))), ..Default::default()
                };
                compile_ahead::compile(&owned, &loaders, &[unit], judge.as_deref(), |_, _| {})
            });
        loaded.map_err(|lost| failure(&descriptor.package_id, captured, lost))
    })
}
