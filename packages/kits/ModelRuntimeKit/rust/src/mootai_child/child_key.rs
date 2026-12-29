use crate::ModelComputeUnit;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct ChildKey {
    pub(super) model: String,
    pub(super) start_unit: Option<ModelComputeUnit>,
}

impl ChildKey {
    pub(super) fn new(model: &str, start_unit: Option<ModelComputeUnit>) -> Self {
        Self { model: model.into(), start_unit: start_unit.filter(|unit| *unit != ModelComputeUnit::NeuralEngine) }
    }
}
