//! `FederatedReadRefusalReason`: Why a federated read was refused.

/// Why a federated read was refused.
///
/// Carried by `GeniusLocusKitError::CrossEstateReadRefused`. Variants
/// distinguish "never authorized", "authorization lapsed", "budget
/// exhausted", and "custody mode refused" so the caller can surface a
/// meaningful message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FederatedReadRefusalReason {
    /// No active (non-revoked) grant names the requester.
    NoActiveGrant,
    /// A matching grant exists but its lifetime elapsed at `now`.
    GrantExpired,
    /// The grant was revoked. Normally unreachable via the active-grant
    /// path (revoked grants are excluded from `GrantStore::active`), but
    /// included for completeness and future-proofing.
    GrantRevoked,
    /// The grant's `inference_remaining_budget` reached zero. Every
    /// federated recall debits `BUDGET_DEBIT_PER_READ` (0.01 per read,
    /// ~100 reads on a full 1.0 budget). Budget <= 0 refuses all reads.
    ///
    /// Chosen rule (spec §6 is silent on debit quantum; fail-closed wins):
    /// debit = 0.01 per read. A fresh grant (budget=1.0) supports ~100
    /// reads.
    BudgetExhausted,
    /// The grant's `custody_mode` refused the recall at the cryptographic
    /// gate. Specific sub-reasons:
    ///   - `Mediated` (mode 1): vault does not hold the scope key.
    ///   - `HandedOver` (mode 2): never raises this; expiry check covers it.
    ///   - `DecayDerived` (mode 3): lifetime expiry covers it; never raises this.
    ///   - `TimeAging` (mode 4): effective content level decayed to 0 (floor 0).
    CustodyRefused,

    /// The grant's Ed25519 signature does not verify against the GRANTER's
    /// registered identity public key.
    ///
    /// Trust derives from the estate registry (the manifest-persisted public key),
    /// not from any field in the grant blob — same registered-key trust anchor
    /// as the F-3 `pull()` hardening in ConvergenceKit `FederationSyncEngine`.
    ///
    /// Migration posture: `federated_recall` is local in-process (I-13 invariant).
    /// An empty signature is allowed with a logged warning; a non-empty signature
    /// that fails verification is always rejected.
    InvalidGrantSignature,
}
