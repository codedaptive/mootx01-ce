use std::sync::Arc;
use crate::compile_ahead::{self, CompileAheadQueue};
use crate::{ModelComputeUnit, ModelHostError, ModelHostLoaders};

pub(super) type ModelLoad<T> = dyn Fn(&str, ModelComputeUnit) -> Result<Arc<T>, ModelHostError> + Send + Sync;
pub(super) type Hosting<T> = fn(&str, Box<ModelLoad<T>>) -> ModelHostLoaders;

pub(super) fn compiling_ahead_by_model<T: ?Sized + 'static>(load: Arc<ModelLoad<T>>, queue: Arc<CompileAheadQueue>,
                                                             hosting: Hosting<T>) -> Box<ModelLoad<T>> {
    Box::new(move |model, preferred| {
        let (again, on) = (Arc::clone(&load), Arc::clone(&queue));
        let (loaded, captured) = compile_ahead::load_at_use(model, &queue, || load(model, preferred), move |id, unit| {
            compile_ahead::compile_model(id, &hosting(id, compiling_ahead_by_model(Arc::clone(&again), Arc::clone(&on), hosting)),
                &[unit], |_, _| {})
        });
        loaded.map_err(|error| captured.waiting.map_or(error, |waiting| compile_ahead::waiting_on_compile_ahead(model, &waiting.reason)))
    })
}
