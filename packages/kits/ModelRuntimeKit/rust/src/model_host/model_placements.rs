use std::sync::Mutex;
use super::{ModelComputeUnit, ModelPlacement};

#[derive(Default)]
pub struct ModelPlacements {
    pub(super) state: Mutex<(Vec<(Option<ModelComputeUnit>, ModelPlacement)>, Vec<ModelPlacement>)>,
}
