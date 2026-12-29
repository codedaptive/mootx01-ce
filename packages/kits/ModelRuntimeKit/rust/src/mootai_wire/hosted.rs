use crate::process_policy;
use crate::{HostedPlacement, ModelPlacement};

pub fn hosted(placement: Option<ModelPlacement>) -> Option<HostedPlacement> {
    placement.map(|placement| HostedPlacement {
        unit: placement.unit,
        fallback_reason: placement.fallback_reason.or_else(|| process_policy::gpu_first_models()
            .contains(&placement.model).then(|| "started GPU-first (--gpu-first)".into()))
            .or_else(|| process_policy::start_unit_reason(Some(placement.unit), process_policy::start_unit())),
    })
}
