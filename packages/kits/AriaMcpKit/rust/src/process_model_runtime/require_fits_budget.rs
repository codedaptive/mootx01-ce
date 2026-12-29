use model_runtime_kit::{ModelPackageDescriptor,RuntimeFailure};
use super::process_budget;

/// Refuses a package whose measured peak alone exceeds the process budget
/// (`ResourceDenied`): no admission could ever load it, so a source would wait
/// for it for ever; refused at activation, fact extraction stays off with the
/// reason.
pub(crate) fn require_fits_budget(descriptor:&ModelPackageDescriptor)->Result<(),RuntimeFailure> {
    if descriptor.estimated_peak_bytes>process_budget() {Err(RuntimeFailure::ResourceDenied)} else {Ok(())}
}
