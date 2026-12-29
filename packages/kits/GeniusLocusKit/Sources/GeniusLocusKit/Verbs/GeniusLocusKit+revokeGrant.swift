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
    /// Revoke a grant on the estate addressed by `handle`.
    ///
    /// Writes its effect before it reads the grant (GENIUSLOCUSKIT_SPEC
    /// § grant revocation order), so a grant with a stored value that does
    /// not decode is still revoked and cannot come back live when that value
    /// is repaired:
    /// 1. `exists(id:)` counts the id; an absent id is `grantNotFound` and
    ///    nothing is written.
    /// 2. Any mode-1 scope key leaves the vault so subsequent `access` fails
    ///    closed (cryptographic clawback), before and independent of the
    ///    storage write.
    /// 3. The revocation record is written where `revoked_at` is NULL (the
    ///    first revocation instant stands; best-effort for mode 2, it does
    ///    not fault on an offline recipient). A grant already revoked is
    ///    left as it is and no second audit entry is written.
    /// 4. The grant is read for the audit entry's custody token on a
    ///    best-effort basis: a failed read writes the entry with
    ///    `unreadableGrantCustodyToken`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a stale handle;
    ///   `GrantError.grantNotFound` if no such grant exists; the storage
    ///   error if the count, the revocation write or the audit append fails.
    func revokeGrant(
        _ handle: EstateHandle,
        grantID: UUID,
        now: Date
    ) async throws {
        _ = try estate(for: handle)
        let (store, vault) = try await ensureGrantSurface(for: handle)
        guard try await store.exists(id: grantID) else {
            throw GrantError.grantNotFound(id: grantID)
        }
        await vault.revoke(grantID: grantID)
        // Already revoked: the first revocation and its audit entry stand.
        guard try await store.revoke(id: grantID, at: now) else {
            GLKLog.kit.debug("revokeGrant \(grantID, privacy: .public) already revoked")
            return
        }
        // Best-effort read, after the revocation is durable and the key is
        // gone: any failure (a value that does not decode, a storage error)
        // leaves the grant revoked and records that its custody detail could
        // not be read.
        let custodyToken: String
        if let stored = try? await store.get(id: grantID) {
            custodyToken = stored.grant.custodyMode.columnToken
        } else {
            custodyToken = Self.unreadableGrantCustodyToken
        }
        // Emit the grant-revoked audit entry after the revocation record
        // is written and the mode-1 key is dropped from the vault, so the
        // chain records the lifecycle close.
        try await appendGrantAuditEntry(
            verb: .grantRevoked,
            grantID: grantID,
            custodyToken: custodyToken,
            before: .bitmap(Self.grantActiveBit),
            after: .bitmap(0),
            handle: handle,
            now: now
        )
        GLKLog.kit.debug("revokeGrant \(grantID, privacy: .public)")
    }
}
