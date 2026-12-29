use crate::runtime_state::RuntimeState;
use crate::OnnxRuntimeError;

pub(crate) fn require_loaded(state: &RuntimeState) -> Result<(), OnnxRuntimeError> {
    match state.loaded {
        Some(_) => Ok(()),
        None => Err(OnnxRuntimeError::RuntimeNotLoaded),
    }
}

#[cfg(test)]
#[path = "require_loaded_tests.rs"]
mod tests;
