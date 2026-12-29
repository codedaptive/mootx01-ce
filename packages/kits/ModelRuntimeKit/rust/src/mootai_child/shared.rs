use std::sync::{Arc, Condvar, Mutex};
use crate::ModelComputeUnit;
use super::{ChildSetup, State};

pub(super) struct Shared {
    pub(super) model: String,
    pub(super) requested_unit: Option<ModelComputeUnit>,
    pub(super) setup: Arc<ChildSetup>,
    pub(super) state: Mutex<State>,
    pub(super) changed: Condvar,
}
