// grant_error.rs — GrantError, the errors the grant surface raises.

use uuid::Uuid;

/// Errors raised by the grant surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrantError {
    GrantRevoked(Uuid),
    GrantExpired(Uuid),
    ExperimentalModeNotActivated,
    GrantNotFound(Uuid),
    ScopeKeyUnavailable(Uuid),
    KeyDecayed,
    /// A mode-3 grant was issued with degenerate Lagrange parameters:
    /// `threshold` must be > 0, `total_shares` must be ≥ `threshold`,
    /// and `total_shares` must not exceed `MAX_DECAY_SHARES` (255).
    /// A zero threshold makes reconstruct interpolate an empty point set, which
    /// yields the zero field element: a constant anyone can precompute, breaking
    /// the custody model.
    InvalidCustodyParameters,
    /// The grant store or the grant audit write failed: the storage error's
    /// text (`GrantStoreError`, `StorageError`). Carried here rather than as
    /// `GrantNotFound`, which would name the wrong cause.
    StorageFailure(String),
    /// The estate cannot sign; carries LocusKit's error description verbatim.
    SigningKeyUnavailable(String),
    /// The estate's audit-stamp generator is exhausted (no stamp drawn); the
    /// grant audit entry was not written.
    CounterExhausted,
}
