use crate::{ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure};

/// Builds the backend for one admitted package: the descriptor and, for a
/// judge, the library digest its package was validated against. Swift twin:
/// `CoreAIClassifierWorkerLoop.Load`.
pub type ClassifierLoader<'a> =
    dyn FnMut(&ModelPackageDescriptor, Option<&str>) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> + 'a;
