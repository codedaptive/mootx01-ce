use crate::{HostedPlacement, ModelPackageDescriptor, ModelPlacements, ModelRuntimeBackend, RuntimeFailure};
use super::hosted;

pub(super) fn host_load<F: From<RuntimeFailure>>(
    descriptor: &ModelPackageDescriptor, judge_template_sha256: Option<&str>,
    load: &dyn Fn(&ModelPackageDescriptor, Option<&str>) -> Result<Box<dyn ModelRuntimeBackend>, F>,
) -> Result<(Box<dyn ModelRuntimeBackend>, Option<HostedPlacement>), F> {
    descriptor.validate_assets()?;
    let (backend, placements) = ModelPlacements::capturing(|| load(descriptor, judge_template_sha256));
    Ok((backend?, hosted(placements.into_iter().last())))
}
