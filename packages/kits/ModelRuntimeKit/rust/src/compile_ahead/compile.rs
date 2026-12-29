use crate::{ModelComputeUnit, ModelHostLoaders, ModelPackageDescriptor};
use super::compile_by_model::compile_by_model;
use super::compile_units::failed_units;
use super::ModelUnitCompile;

pub fn compile(descriptor: &ModelPackageDescriptor, loaders: &ModelHostLoaders, units: &[ModelComputeUnit],
               judge_template_sha256: Option<&str>, announce: impl Fn(&str, ModelComputeUnit) + 'static)
    -> Vec<ModelUnitCompile> {
    if descriptor.validate_identity().is_err() {
        return failed_units(&descriptor.package_id, units, "unsupportedPackage");
    }
    let Some(load) = loaders.backend_loader_for(descriptor) else {
        return failed_units(&descriptor.package_id, units, "not hosted");
    };
    compile_by_model(&descriptor.package_id, units, announce, |_| {
        load(descriptor, judge_template_sha256).map(|(mut backend, _)| backend.unload())
    })
}
