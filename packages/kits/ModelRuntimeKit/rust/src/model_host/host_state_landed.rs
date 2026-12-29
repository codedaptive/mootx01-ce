use crate::process_policy;
use super::{HostState, ModelComputeUnit, ModelLoadState, ModelLoadStatus};

pub(super) struct Landed {
    unit: ModelComputeUnit,
    held: bool,
}

impl HostState {
    pub(super) fn record(&mut self, model: &str, mut status: ModelLoadStatus) {
        self.compile_waits.remove(model);
        if let Some(landed) = self.landed.remove(model) {
            if moves_up(model, &status, status.unit, landed.unit) {
                if landed.held {
                    self.landed.insert(model.into(), landed);
                } else {
                    status.reason = Some(ModelLoadStatus::moving_up_reason(landed.unit));
                }
            }
        }
        self.states.insert(model.into(), status);
    }

    pub(super) fn record_compile_wait(&mut self, model: &str, status: ModelLoadStatus) {
        if self.landed.remove(model).is_some() { return; }
        self.compile_waits.insert(model.into());
        self.states.insert(model.into(), status);
    }

    pub(super) fn compile_landed(&mut self, model: &str, unit: ModelComputeUnit, held: bool) {
        match self.states.get(model) {
            Some(status) if status.state == ModelLoadState::Waiting && self.compile_waits.contains(model) => {
                self.states.remove(model);
                self.landed.remove(model);
                self.compile_waits.remove(model);
            }
            Some(status) => {
                let target = self.landed.get(model).map(|landed| landed.unit).or_else(|| status.move_up_unit()).or(status.unit);
                if moves_up(model, status, target, unit) { self.landed.insert(model.into(), Landed { unit, held: true }); }
            }
            None if self.loading(model) => {
                let landed = self.landed.entry(model.into()).or_insert(Landed { unit, held });
                if unit < landed.unit { *landed = Landed { unit, held }; }
            }
            None => {}
        }
    }

    pub(super) fn advertise_held(&mut self, model: &str) {
        match self.states.get_mut(model) {
            None => if let Some(landed) = self.landed.get_mut(model) { landed.held = false; },
            Some(status) => if let Some(landed) = self.landed.remove(model) {
                if moves_up(model, status, status.unit, landed.unit) {
                    status.reason = Some(ModelLoadStatus::moving_up_reason(landed.unit));
                }
            },
        }
    }

    pub(super) fn forget_landed_unless_loading(&mut self, model: &str) {
        if !self.loading(model) && !self.states.contains_key(model) { self.landed.remove(model); }
    }

    fn loading(&self, model: &str) -> bool {
        self.encoding.contains_key(model) || self.scoring.contains_key(model)
            || self.loading_backends.contains_key(model) || self.loading_hosted.contains_key(model)
    }
}

fn moves_up(model: &str, status: &ModelLoadStatus, target: Option<ModelComputeUnit>, landed: ModelComputeUnit) -> bool {
    status.state == ModelLoadState::RunningLower && target.is_some_and(|target| target > landed)
        && !(landed == ModelComputeUnit::NeuralEngine && process_policy::gpu_first_models().contains(model))
}
