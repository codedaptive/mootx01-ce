use std::sync::Arc;
use crate::ModelComputeUnit;
use super::{capturing, Captured, CompileAheadQueue, ModelUnitCompile};

pub fn load_at_use<T>(
    model: &str,
    queue: &CompileAheadQueue,
    load: impl FnOnce() -> T,
    compile: impl Fn(&str, ModelComputeUnit) -> Vec<ModelUnitCompile> + Send + Sync + 'static,
) -> (T, Captured) {
    let (value, captured) = capturing(load);
    let (compile, owned): (Arc<_>, Arc<str>) = (Arc::new(compile), model.into());
    for &unit in &captured.missing {
        let (compile, model_owned) = (Arc::clone(&compile), Arc::clone(&owned));
        queue.enqueue(model, unit, Box::new(move || compile(&model_owned, unit)));
    }
    (value, captured)
}
