use std::sync::Mutex;
use super::{ModelComputeUnit, ModelPlacement, ModelPlacements};
use super::model_placements_capture::capture;

const UNSENT_LIMIT: usize = 64;

static SHARED: ModelPlacements = ModelPlacements { state: Mutex::new((Vec::new(), Vec::new())) };

impl ModelPlacements {
    pub fn shared() -> &'static ModelPlacements {
        &SHARED
    }

    pub fn record(&self, placement: ModelPlacement) {
        self.record_for(placement, None);
    }

    pub fn record_for(&self, placement: ModelPlacement, start_unit: Option<ModelComputeUnit>) {
        let start_unit = start_unit.filter(|unit| *unit != ModelComputeUnit::NeuralEngine);
        {
            let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
            let (latest, unsent) = &mut *state;
            latest.retain(|(unit, held)| held.model != placement.model || *unit != start_unit);
            latest.push((start_unit, placement.clone()));
            unsent.push(placement.clone());
            if unsent.len() > UNSENT_LIMIT { let excess = unsent.len() - UNSENT_LIMIT; unsent.drain(..excess); }
        }
        capture(&placement);
    }

    pub fn all(&self) -> Vec<ModelPlacement> {
        let state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        let mut latest = state.0.clone();
        latest.sort_by(|(left_unit, left), (right_unit, right)|
            left.model.cmp(&right.model).then(left_unit.cmp(right_unit)));
        latest.into_iter().map(|(_, placement)| placement).collect()
    }

    pub fn take_unsent(&self) -> Vec<ModelPlacement> {
        std::mem::take(&mut self.state.lock().unwrap_or_else(|p| p.into_inner()).1)
    }
}
