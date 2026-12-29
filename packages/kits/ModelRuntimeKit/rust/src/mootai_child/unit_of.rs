use crate::{ModelComputeUnit, ModelLoadState};
use super::State;

/// The chip `model`'s requests run on, from the latest load states; `None`
/// when not yet known (the child places it) or while it is waiting or off.
pub(super) fn unit_of(st: &State, model: &str) -> Option<ModelComputeUnit> {
    let status = st.states.get(model)?;
    matches!(status.state, ModelLoadState::Running | ModelLoadState::RunningLower).then_some(status.unit).flatten()
}
