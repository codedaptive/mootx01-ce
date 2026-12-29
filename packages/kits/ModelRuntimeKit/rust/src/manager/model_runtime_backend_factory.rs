use crate::{ModelPackageDescriptor, RuntimeFailure};
use super::ModelRuntimeBackend;

/// Loads backends for registered packages. The manager shares one factory behind an Arc, hence Send and Sync.
/// `load` is called only for a package that is not resident.
pub trait ModelRuntimeBackendFactory: Send+Sync {
    /// Loads the backend for `descriptor`, after `validate_assets` has passed. `session` calls it under the manager lock.
    /// A slow load therefore blocks other manager calls. Its error is returned to the caller unchanged.
    fn load(&self,descriptor:&ModelPackageDescriptor)->Result<Box<dyn ModelRuntimeBackend>,RuntimeFailure>;
}
