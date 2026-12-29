//! `FederationObserverDrainError`: why `wait_for_observer_drain` failed, with
//! its `Display` and `Error` impls.

use std::fmt;

/// Why `wait_for_observer_drain` did not return `Ok`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FederationObserverDrainError {
    /// A push-eligible manifest table (the first in manifest order) has no
    /// marker. Raised before any write.
    MissingMarker { table: String },
    /// A marker's primary-key value is not a UUID. Raised before any write.
    MarkerKeyNotUuid { table: String },
    /// `_fed_outbox` already holds an entry for a marker's key, in either UUID
    /// spelling. Raised before any write.
    MarkerAlreadyQueued { table: String },
    /// The first marked table whose marker entry did not reach `_fed_outbox`
    /// before the timeout. The marker rows stay written.
    TimedOut { table: String },
    /// A storage read or write failed; `detail` is the storage error's text.
    Storage { detail: String },
}

impl fmt::Display for FederationObserverDrainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingMarker { table } => write!(f, "push-eligible table `{table}` has no drain marker"),
            Self::MarkerKeyNotUuid { table } => write!(f, "drain marker key for `{table}` is not a UUID"),
            Self::MarkerAlreadyQueued { table } => write!(f, "drain marker key for `{table}` is already queued in _fed_outbox"),
            Self::TimedOut { table } => write!(f, "drain marker for `{table}` did not reach _fed_outbox in time"),
            Self::Storage { detail } => write!(f, "storage failure during the drain wait: {detail}"),
        }
    }
}

impl std::error::Error for FederationObserverDrainError {}
