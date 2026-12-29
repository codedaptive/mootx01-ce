import Foundation

/// Append-only storage seam for immutable policy entries.
///
/// The store is transport. It can prove that an exact content-addressed graph
/// reached storage and that the graph's structural bindings hold; it cannot
/// admit authority, because it holds none of the inputs authority requires.
/// `compareAndAdvance` is the only member that acts on validated authority, and
/// only because `SecretPolicyAdvancePrecondition` cannot be constructed without
/// a `SecretControlSnapshot` that `SecretPolicyValidator` produced.
public protocol SecretSyncPolicyStore: Sendable {
    func stagedPolicy(
        for scopeID: SecretScopeID,
        epoch: UInt64
    ) async throws -> SecretPolicyStoreEntry?

    /// Reconstructs the graph the mutable scope head references at `epoch`,
    /// making no claim about its authority.
    ///
    /// Reconstruction proves content-addressing — every record's digest matches
    /// its canonical bytes — together with the predecessor chain and the
    /// recipient-to-purge correspondence. It proves nothing about authority:
    /// signature fields are carried as opaque bytes and no verifier runs,
    /// because a store holds neither trusted credentials, nor an external
    /// freshness commitment, nor a signature verifier.
    ///
    /// The scope head is mutable transport. A party able to write records into
    /// the backing database can stage a structurally valid graph carrying
    /// arbitrary signature bytes and point the head at it. A conformer that
    /// answers by reading such a head therefore returns `.staged`: it has no
    /// basis for any stronger claim. A conformer that already holds
    /// validator-admitted material may return it as it stands — what this
    /// requirement forbids is inferring authority from the head.
    ///
    /// The caller — which does hold credentials, a verifier and a freshness
    /// commitment — must validate through `SecretPolicyValidator` before
    /// treating the result as authoritative. This is the hydration path after a
    /// restart, not a trust decision.
    ///
    /// The returned entry's own `credentials` and `trustRecords` are part of
    /// that untrusted graph and must never be used as the validator's trusted
    /// set. Doing so would validate a forgery against itself: an attacker who
    /// staged the graph chose those records too. The trusted set comes from the
    /// caller's own custody, never from the material being checked.
    func unvalidatedHeadPolicy(
        for scopeID: SecretScopeID,
        epoch: UInt64
    ) async throws -> SecretPolicyStoreEntry?

    func policyHead(
        for scopeID: SecretScopeID
    ) async throws -> SecretPolicyStoreHead?

    func appendStagedPolicy(
        _ entry: SecretPolicyStoreEntry
    ) async throws

    func compareAndAdvance(
        _ precondition: SecretPolicyAdvancePrecondition
    ) async throws -> SecretPolicyAdvanceResult

    /// Cancels a full-loss recovery before its final head write is issued.
    func cancelRecoveryAdvance(
        _ precondition: SecretPolicyAdvancePrecondition
    ) async -> SecretRecoveryAdvanceCancellationResult
}
