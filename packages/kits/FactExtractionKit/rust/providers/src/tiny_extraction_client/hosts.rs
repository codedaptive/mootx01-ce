use model_runtime_kit::ModelPackageDescriptor;

use super::HOSTED_ARCHITECTURES;

/// Whether the mootai child hosts `descriptor` as a package: one of
/// `HOSTED_ARCHITECTURES`, or a judge (`fact_judge_runtime::BACKEND_ABI`).
pub fn hosts(descriptor: &ModelPackageDescriptor) -> bool {
    descriptor.backend_abi == crate::fact_judge_runtime::BACKEND_ABI
        || HOSTED_ARCHITECTURES.contains(&descriptor.architecture.as_str())
}
