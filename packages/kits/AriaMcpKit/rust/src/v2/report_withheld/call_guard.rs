//! The guard that holds the enclosing call's state while one dispatch runs.
use super::state::State;

pub(crate) struct CallGuard(pub(super) State);
