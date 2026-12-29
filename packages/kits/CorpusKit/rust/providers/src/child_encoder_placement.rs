use corpus_kit::encoder::ComputePlacement;
use model_runtime_kit::{ModelLoadState, ModelLoadStatus};

use crate::placement_unit_of::placement_unit_of;

pub(crate) fn child_encoder_placement(status: Option<&ModelLoadStatus>) -> Option<ComputePlacement> {
    let status = status?;
    let fallback_reason = match status.state {
        ModelLoadState::Running => None,
        ModelLoadState::RunningLower => status.reason.clone(),
        ModelLoadState::Waiting | ModelLoadState::Off => return None,
    };
    Some(ComputePlacement { unit: placement_unit_of(status.unit?), fallback_reason, provider: "mootai".into() })
}
