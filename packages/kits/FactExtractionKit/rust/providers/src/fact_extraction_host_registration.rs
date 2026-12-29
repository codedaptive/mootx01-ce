mod arctic_backend;
mod arctic_head_scorer;
mod arctic_head_scorer_for_onnx_arctic_member;
mod arctic_head_scorer_for_onnx_arctic_selector;
mod core_ai_member_refusal;
mod serves;
#[cfg(test)]
mod tests;

use std::path::Path;

use model_runtime_kit::mootai_wire::backend_loader;
use model_runtime_kit::{BackendRegistration, ModelPackageDescriptor, ModelRuntimeBackend, ModelRuntimeBackendFactory,
    RuntimeFailure};

use crate::arctic_selector::ARCTIC_MEMBER_ARCHITECTURE;
use crate::fact_judge_admission::admit_judge;
use crate::fact_judge_runtime::BACKEND_ABI;
use crate::onnx_arctic_member::OnnxArcticMember;
use crate::onnx_arctic_selector::OnnxArcticSelector;
use crate::OnnxGliclassBackendFactory;
use arctic_backend::ArcticBackend;
use arctic_head_scorer::ArcticHeadScorer;
use core_ai_member_refusal::refuse_core_ai_member;
use serves::serves;

pub fn fact_extraction_host_registration(
    library_digest: impl Fn(&ModelPackageDescriptor) -> Option<String> + Send + Sync + 'static,
) -> BackendRegistration {
    BackendRegistration {
        name: "fact-extraction-candle".into(),
        matches: Box::new(serves),
        load: backend_loader(move |descriptor, judge_template_sha256| {
            if descriptor.backend_abi == BACKEND_ABI { return admit_judge(descriptor, judge_template_sha256); }
            match descriptor.architecture.as_str() {
                ARCTIC_MEMBER_ARCHITECTURE => {
                    refuse_core_ai_member(descriptor).map_err(|_| RuntimeFailure::UnsupportedPackage)?;
                    arctic(descriptor, "member_manifest.json", |directory| Ok(Box::new(OnnxArcticMember::load(directory)?)))
                }
                "arctic-cls-multihead-v1" => {
                    let digest = library_digest(descriptor).ok_or(RuntimeFailure::UnsupportedPackage)?;
                    arctic(descriptor, "selector_manifest.json", |directory| {
                        Ok(Box::new(OnnxArcticSelector::load(directory, &digest)?))
                    })
                }
                "gliclass-onnx" => OnnxGliclassBackendFactory.load(descriptor),
                _ => Err(RuntimeFailure::UnsupportedPackage),
            }
        }),
    }
}

fn arctic(descriptor: &ModelPackageDescriptor, manifest: &str,
          load: impl FnOnce(&Path) -> Result<Box<dyn ArcticHeadScorer>, RuntimeFailure>)
    -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
    let manifest = descriptor.assets.iter().find(|asset| asset.name == manifest).ok_or(RuntimeFailure::AssetMismatch)?;
    let directory = Path::new(&manifest.path).parent().ok_or(RuntimeFailure::AssetMismatch)?;
    Ok(Box::new(ArcticBackend(load(directory)?)))
}
