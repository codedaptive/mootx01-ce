use super::EstateFactModel;

impl From<model_runtime_kit::ModelPlacement> for EstateFactModel {
    fn from(placement: model_runtime_kit::ModelPlacement) -> Self {
        Self {
            model: placement.model,
            requested_unit: placement.requested_unit.as_str().to_owned(),
            unit: placement.unit.as_str().to_owned(),
            fallback_reason: placement.fallback_reason,
        }
    }
}
