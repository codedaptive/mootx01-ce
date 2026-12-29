use model_runtime_kit::{ModelPackageDescriptor,ModelRuntimeBackend,ModelRuntimeBackendFactory,RuntimeFailure};
use super::InProcessFactory;

/// The native backend for `descriptor` loaded in this process: the finders'
/// members, the Arctic selector, a judge from `JUDGE_BACKENDS`, and whatever
/// `backend_registrations()` matches (the lattice classifier and LLMLingua,
/// through their kits' registrations). It never reads the mootai child seam,
/// so mootai, which calls this to host its own models, can never start a child
/// of itself. A Tiny is not a package here (`UnsupportedPackage`): mootai hosts
/// the Tiny through its start options.
pub fn product_backend(descriptor:&ModelPackageDescriptor)->Result<Box<dyn ModelRuntimeBackend>,RuntimeFailure> {
    InProcessFactory.load(descriptor)
}
