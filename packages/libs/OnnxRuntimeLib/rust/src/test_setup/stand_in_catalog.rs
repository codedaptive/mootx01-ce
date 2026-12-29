use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::ep_ready_state::EpReadyState;

pub(crate) struct StandInCatalog {
    pub(crate) states: RefCell<BTreeMap<String, EpReadyState>>,
    pub(crate) paths: BTreeMap<String, PathBuf>,
    pub(crate) ensure_answer: Result<Option<()>, i32>,
    pub(crate) ready_state_failure: Option<i32>,
    pub(crate) ensure_calls: Cell<usize>,
}

impl StandInCatalog {
    pub(crate) fn new(
        states: &[(&str, EpReadyState)],
        paths: &[(&str, &str)],
        ensure_answer: Result<Option<()>, i32>,
        ready_state_failure: Option<i32>,
    ) -> Self {
        StandInCatalog {
            states: RefCell::new(states.iter().map(|(name, state)| (name.to_string(), *state)).collect()),
            paths: paths.iter().map(|(name, path)| (name.to_string(), PathBuf::from(path))).collect(),
            ensure_answer,
            ready_state_failure,
            ensure_calls: Cell::new(0),
        }
    }
}
