import Foundation
import LocusKit

/// Why a cross-estate federated read was refused.
///
/// This is the payload of `GeniusLocusKitError.crossEstateReadRefused`
/// and the assertion surface for the A-versus-C refusal conformance
/// tests (federation disclosure controls, cookbook
/// I-23). The substrate refuses — it never returns silently empty —
/// when the source estate holds no valid grant naming the requester.
public enum FederatedReadRefusalReason: Sendable, Equatable {

    /// The source estate holds no active grant naming the requester as
    /// grantee. This is the A-versus-C case: B answers A only from
    /// B-authored or B-to-A-granted content, so a read of C's content by
    /// A — with no C-to-A grant — refuses here. Revocation also surfaces
    /// as this reason: a revoked grant is dropped from
    /// `GrantStore.active()`, so after revocation the requester simply
    /// has no active grant.
    case noActiveGrant

    /// A grant naming the requester exists but its lifetime has elapsed
    /// at the evaluation instant `now`. Distinguished from
    /// `noActiveGrant` so the caller can tell "never authorized" from
    /// "authorization lapsed".
    case grantExpired

    /// Defensive: the grant store returned a grant that is marked
    /// revoked. `GrantStore.active()` already excludes revoked grants, so
    /// this reason is unreachable through the active-grant path and is
    /// reserved for a store that ever hands back a revoked row. Modeled
    /// explicitly so the refusal vocabulary is complete per §13.
    case grantRevoked

    /// The grant's `inferenceRemainingBudget` has reached zero. Every
    /// federated recall that reads from the source estate debits the
    /// budget by `GeniusLocusKit.budgetDebitPerRead` (0.01 per read,
    /// representing ~100 reads on a fresh 1.0 allotment). When the budget
    /// falls to zero or below, all further reads are refused regardless
    /// of expiry or scope. The debit is persisted atomically with the
    /// read so concurrent calls cannot double-spend below zero.
    ///
    /// The 0.01 quantum is a fail-closed choice; spec §6 is silent on the debit quantum.
    case budgetExhausted

    /// The grant's `custodyMode` refused the recall at the cryptographic
    /// gate. Specific sub-reasons:
    ///   - `.mediated` (mode 1): the scope-key vault no longer holds the
    ///     key for this grant — it was dropped by a revoke or the estate
    ///     restarted without reloading the vault. A live request cannot be
    ///     served. The requester must re-request the grant.
    ///   - `.decayDerived` (mode 3): the xi shares drifted past threshold
    ///     K and the decay-derived key is permanently unrecoverable.
    ///   - `.handedOver` (mode 2): never raises this reason — the key was
    ///     handed to the recipient and reads proceed offline within the
    ///     grant window; the existing expiry check covers mode-2 lifetime.
    ///   - `.timeAging` (mode 4): the grant's effective content level decayed
    ///     to 0 (only reachable with a floor of 0) — the capability has aged
    ///     out of all access. A grant with a positive floor never raises this.
    case custodyRefused

    /// The grant's Ed25519 signature does not verify against the GRANTER's
    /// registered identity public key.
    ///
    /// Trust derives from the estate registry (the key material stored at
    /// `Estate.open` time), not from any field in the grant blob itself —
    /// the same trust anchor as ConvergenceKit `FederationSyncEngine.pull()`.
    ///
    /// Migration posture: `federatedRecall` is strictly local in-process
    /// (I-13 invariant — both estates open in the same kit instance, no
    /// network crossing). An empty signature is allowed with a logged
    /// warning because local grants that predate the signing scheme carry
    /// no cross-estate exposure. A non-empty signature that fails
    /// verification is always rejected, regardless of path.
    case invalidGrantSignature
}
