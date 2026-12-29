use std::path::PathBuf;

use super::stand_in_catalog::StandInCatalog;
use crate::ep_ready_state::EpReadyState;
use crate::provider_catalog::ProviderCatalog;

impl ProviderCatalog for StandInCatalog {
    fn ready_state(&self, name: &str) -> Result<Option<EpReadyState>, i32> {
        match self.ready_state_failure {
            Some(hresult) => Err(hresult),
            None => Ok(self.states.borrow().get(name).copied()),
        }
    }

    fn ensure_ready(&self, name: &str) -> Result<Option<()>, i32> {
        self.ensure_calls.set(self.ensure_calls.get() + 1);
        if self.ensure_answer == Ok(Some(())) {
            self.states.borrow_mut().insert(name.to_string(), EpReadyState::Ready);
        }
        self.ensure_answer
    }

    fn library_path(&self, name: &str) -> Option<PathBuf> {
        self.paths.get(name).cloned()
    }
}
