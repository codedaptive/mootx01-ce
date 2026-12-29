use model_runtime_kit::ModelPackageDescriptor;

use crate::arctic_selector::ARCTIC_MEMBER_ARCHITECTURE;
use crate::fact_judge_runtime::BACKEND_ABI;
use crate::gliclass_member::MEMBER_MANIFEST;

pub(super) fn serves(descriptor: &ModelPackageDescriptor) -> bool {
    descriptor.backend_abi == BACKEND_ABI
        || descriptor.architecture == ARCTIC_MEMBER_ARCHITECTURE
        || descriptor.architecture == "arctic-cls-multihead-v1"
        || (descriptor.architecture == "gliclass-onnx"
            && descriptor.assets.iter().any(|asset| asset.name == MEMBER_MANIFEST))
}
