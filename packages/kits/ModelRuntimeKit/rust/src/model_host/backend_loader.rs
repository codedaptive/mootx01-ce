use crate::{ModelPackageDescriptor, ModelRuntimeBackend};
use super::{HostedPlacement, ModelHostError};

/// Loads a runtime package (a classifier, a judge, LLMLingua) and says where it
/// landed; a judge's package is read against its template digest.
pub type BackendLoader = Box<dyn Fn(&ModelPackageDescriptor, Option<&str>)
    -> Result<(Box<dyn ModelRuntimeBackend>, Option<HostedPlacement>), ModelHostError> + Send + Sync>;
