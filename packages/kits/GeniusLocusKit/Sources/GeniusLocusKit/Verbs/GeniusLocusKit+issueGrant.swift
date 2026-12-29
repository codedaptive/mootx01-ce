import Foundation
import IntellectusLib
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Issue a federation grant from the estate addressed by `handle`.
    ///
    /// Per federation disclosure controls and Appendix
    /// B. The grant is signed by the estate's Ed25519 identity key, then
    /// persisted to the estate's `grants` table. The scope key is
    /// handled per custody mode: mode 1 retains it in the vault and
    /// returns nil; mode 2 returns it to the caller and retains nothing;
    /// mode 3 (decay-derived) reconstructs and returns it to the caller
    /// and retains nothing (no-vault posture). Mode 3 requires confirmed
    /// IP clearance (`experimentalIPClearanceConfirmed: true`) and raises
    /// `experimentalModeNotActivated` without it.
    ///
    /// - Parameters:
    ///   - handle: the issuing estate. Must be open in this kit.
    ///   - options: grant terms, including the grantee estate id.
    ///   - now: issue instant, supplied so issuance is deterministic and
    ///     testable. The grant is issued at the millisecond the store keeps
    ///     (`Grant.storedInstant`).
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a stale handle;
    ///   `GrantError` for a gated custody mode;
    ///   `GeniusLocusKitError.invalidManifest` for a signing identity unavailable
    ///   because this instance is non-federating (`notFederating`), its key was
    ///   absent at open (`absent`), or its stored key did not match the manifest
    ///   at open (`mismatch`). The detail is LocusKit's diagnostic verbatim.
    func issueGrant(
        _ handle: EstateHandle,
        _ options: GrantOptions,
        now: Date
    ) async throws -> IssueGrantResult {
        let estate = try estate(for: handle)
        // Gate experimental custody modes before any key or storage work.
        try Self.gateCustody(options.custodyMode)
        let identityKey = try await signingIdentity(for: estate)

        // Build and sign the grant. The initial budget is always the full
        // allotment (1.0) — this is load-bearing for cross-leg signature
        // verification: CrossEstateFederation always reconstructs the
        // canonical payload with inferenceRemainingBudget: 1.0 regardless
        // of the current debited value, matching what was signed here.
        // Invariant: every grant leaves issueGrant with
        // inferenceRemainingBudget == 1.0.
        //
        // The grant is signed over the instants a store round trip returns, so
        // the signature verifies after it is read back (R-22). `issuedAt`
        // (`now`) and the time-aging start are stored as whole milliseconds,
        // and `until` is stored in `lifetime_json` as millisecond ISO-8601
        // text, so every signed instant is taken to the millisecond.
        let id = UUID()
        let issuedAt = Grant.storedInstant(now)
        let lifetime: GrantLifetime
        if case .until(let deadline) = options.lifetime {
            lifetime = .until(Grant.storedInstant(deadline))
        } else {
            lifetime = options.lifetime
        }
        let custodyMode: CustodyMode
        if case .timeAging(let policy) = options.custodyMode {
            custodyMode = .timeAging(DecayPolicy(halfLifeSeconds: policy.halfLifeSeconds,
                                                 startedAt: Grant.storedInstant(policy.startedAt),
                                                 floor: policy.floor))
        } else {
            custodyMode = options.custodyMode
        }
        let payload = Grant.canonicalPayload(
            id: id,
            granteeEstateID: options.granteeEstateID,
            scope: options.scope,
            contentLevel: options.contentLevel,
            lifetime: lifetime,
            custodyMode: custodyMode,
            reSharePermission: options.reSharePermission,
            inferenceRemainingBudget: 1.0,
            issuedAt: issuedAt
        )
        let signature = try identityKey.signature(for: payload)
        let grant = Grant(
            id: id,
            granteeEstateID: options.granteeEstateID,
            scope: options.scope,
            contentLevel: options.contentLevel,
            lifetime: lifetime,
            custodyMode: custodyMode,
            reSharePermission: options.reSharePermission,
            inferenceRemainingBudget: 1.0,
            issuedAt: issuedAt,
            signature: signature
        )

        let (store, vault) = try await ensureGrantSurface(for: handle)
        try await store.insert(grant)
        // Pass raw key bytes rather than the CryptoKit PrivateKey so ScopeKeyVault
        // carries no CryptoKit dependency. The signing op above (identityKey.signature)
        // still uses CryptoKit; only the HKDF IKM path is raw bytes.
        let scopeKey = try await vault.issue(grant: grant, identityKeyRawBytes: [UInt8](identityKey.rawRepresentation))
        // Emit the grant-issued audit entry now that the grant is
        // persisted and the scope key is in custody, so the estate's
        // unified chain records the grant lifecycle.
        try await appendGrantAuditEntry(
            verb: .grantIssued,
            grantID: grant.id,
            custodyToken: grant.custodyMode.columnToken,
            before: .null,
            after: .bitmap(Self.grantActiveBit),
            handle: handle,
            now: now
        )
        GLKLog.kit.debug("issueGrant \(id, privacy: .public) custody=\(grant.custodyMode.columnToken, privacy: .public)")
        return IssueGrantResult(grant: grant, scopeKey: scopeKey)
    }
}
