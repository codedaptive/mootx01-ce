//! `InMemoryVerifierStore`: a manager lane verifier store held in memory only.

use super::manager_lane_file_error::ManagerLaneFileError;
use super::manager_lane_verifier::ManagerLaneVerifier;
use super::manager_lane_verifier_store::ManagerLaneVerifierStore;
use std::sync::{Mutex, PoisonError};

/// Holds at most one verifier; a save replaces it.
#[derive(Debug, Default)]
pub struct InMemoryVerifierStore(Mutex<Option<ManagerLaneVerifier>>);

impl ManagerLaneVerifierStore for InMemoryVerifierStore {
    fn load(&self) -> Result<Option<ManagerLaneVerifier>, ManagerLaneFileError> {
        Ok(self.0.lock().unwrap_or_else(PoisonError::into_inner).clone())
    }

    fn save(&self, verifier: ManagerLaneVerifier) -> Result<(), ManagerLaneFileError> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(verifier);
        Ok(())
    }
}

#[cfg(test)] #[path = "in_memory_verifier_store_tests.rs"] mod tests;
