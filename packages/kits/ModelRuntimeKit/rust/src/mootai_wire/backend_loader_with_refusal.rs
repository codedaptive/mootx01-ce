use std::sync::Arc;
use crate::compile_ahead::{self, Captured, CompileAheadQueue};
use crate::process_policy;
use crate::{BackendLoader, ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure};
use super::backend_loader::{compiling_ahead, failed_by_name};
use super::engine_refused_by_rule;

pub fn backend_loader_with_refusal(label: &'static str,
    load: impl Fn(&ModelPackageDescriptor, Option<&str>) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure>
    + Send + Sync + 'static) -> BackendLoader {
    compiling_ahead(Arc::new(load), Arc::new(move |model: &str, captured: Captured, lost: RuntimeFailure|
        compile_ahead::host_error_for_captured(model, captured, lost, |failure| match failure {
            RuntimeFailure::ResourceDenied => engine_refused_by_rule(label, process_policy::engine_refusal_rule())
                .unwrap_or_else(|| failed_by_name(failure)),
            failure => failed_by_name(failure),
        })), CompileAheadQueue::shared())
}
