//! `StatsStore`'s not-open refusal: the public classifier, the refusal value and the
//! admission every public I/O method takes first.

use super::admission::Admission;
use super::StatsStore;
use crate::ObserverSinkError;

impl StatsStore {
    pub fn is_not_open_refusal<E: Clone + Into<ObserverSinkError>>(error: &E) -> bool {
        matches!(
            error.clone().into(),
            ObserverSinkError::Storage(persistence_kit::StorageError::BackendUnavailable { reason })
                if reason == Self::NOT_OPEN_REASON
        )
    }

    /// The not-open refusal value.
    pub(super) fn not_open_refusal() -> persistence_kit::StorageError {
        persistence_kit::StorageError::BackendUnavailable {
            reason: Self::NOT_OPEN_REASON.to_string(),
        }
    }

    pub(super) fn require_open(&self) -> Result<Admission<'_>, persistence_kit::StorageError> {
        self.gate.admit_io().ok_or_else(Self::not_open_refusal)
    }
}
