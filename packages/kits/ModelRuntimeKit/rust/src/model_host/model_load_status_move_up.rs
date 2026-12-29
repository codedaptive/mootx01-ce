use super::{ModelComputeUnit, ModelLoadState, ModelLoadStatus};

impl ModelLoadStatus {
    pub fn moving_up_reason(unit: ModelComputeUnit) -> String {
        format!("compiled entry in place on {}; moving up between requests", unit.as_str())
    }

    pub fn move_up_unit(&self) -> Option<ModelComputeUnit> {
        if self.state != ModelLoadState::RunningLower { return None; }
        let reason = self.reason.as_deref()?;
        ModelComputeUnit::ALL.into_iter().find(|unit| reason == Self::moving_up_reason(*unit))
    }
}
