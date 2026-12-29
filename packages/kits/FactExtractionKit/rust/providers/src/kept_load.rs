use fact_extraction_kit::FactExtractionError;
use std::sync::{Mutex, PoisonError};

pub(crate) struct KeptLoad<T>(Mutex<Option<Result<T, String>>>);

impl<T: Clone> KeptLoad<T> {
    pub(crate) fn new() -> Self {
        Self(Mutex::new(None))
    }

    pub(crate) fn get_or_load(&self, load: impl FnOnce() -> Result<T, FactExtractionError>) -> Result<T, FactExtractionError> {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let outcome = match kept.take() {
            Some(outcome) => outcome,
            None => match load() {
                Ok(value) => Ok(value),
                Err(refused @ FactExtractionError::Unavailable(_)) => return Err(refused),
                Err(FactExtractionError::InvalidRequest(reason)) => Err(reason),
                Err(other) => Err(other.to_string()),
            },
        };
        kept.insert(outcome).clone().map_err(FactExtractionError::InvalidRequest)
    }
}

#[cfg(test)]
#[path = "kept_load_tests.rs"]
mod tests;
