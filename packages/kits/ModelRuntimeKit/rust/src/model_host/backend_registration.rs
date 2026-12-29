use crate::ModelPackageDescriptor;
use super::BackendLoader;

/// One kit's loader for the runtime packages it owns (`matches` says which),
/// registered on `ModelHostLoaders`. Swift twin: `ModelBackendRegistration`.
pub struct BackendRegistration {
    /// The registration's name, e.g. `llmlingua2-onnx`, `fact-judge`.
    pub name: String,
    /// Whether this registration loads `descriptor`'s package.
    pub matches: Box<dyn Fn(&ModelPackageDescriptor) -> bool + Send + Sync>,
    /// The loader of a matching package.
    pub load: BackendLoader,
}
