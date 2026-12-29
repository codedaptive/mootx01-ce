use model_runtime_kit::{ModelPackageDescriptor,ModelRuntimeBackend,ModelRuntimeBackendFactory,RuntimeFailure};
use super::{mootai_child,route_load};
use super::child_routed_factory::ChildRoutedFactory;

impl ModelRuntimeBackendFactory for ChildRoutedFactory {
    fn load(&self,descriptor:&ModelPackageDescriptor)->Result<Box<dyn ModelRuntimeBackend>,RuntimeFailure> {
        route_load(descriptor,mootai_child().as_ref())
    }
}
