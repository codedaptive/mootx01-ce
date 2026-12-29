import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

// Internal grant-surface plumbing. Kept in a non-public extension so the
// lazy registries and helpers stay module-internal while the grant verbs
// (`issueGrant`, `revokeGrant`) are the public surface.
extension GeniusLocusKit {
    /// The estate's grant store, or nil if no grant has been issued yet.
    /// Internal so tests can assert persisted state.
    func grantStore(for handle: EstateHandle) -> GrantStore? { grantStores[handle] }

    /// The estate's scope-key vault, or nil if no grant has been issued
    /// yet. Internal for the same reason as `grantStore(for:)`.
    func scopeVault(for handle: EstateHandle) -> ScopeKeyVault? { scopeVaults[handle] }

    /// Return the estate's grant store and scope vault, building them on
    /// first use over the estate's retained storage. The `GrantStore`
    /// init opens the `grants` table there; an estate that records the current
    /// composite without that table throws `EstateFormatError.migrationRequired`.
    /// A handle not in the estate registry, or closed (or closed and reopened) while the store is
    /// built, throws `GeniusLocusKitError.estateNotOpen` and caches nothing.
    func ensureGrantSurface(for handle: EstateHandle) async throws -> (GrantStore, ScopeKeyVault) {
        if let store = grantStores[handle], let vault = scopeVaults[handle] {
            return (store, vault)
        }
        let storage = try openStorage(handle)
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        let store = try await GrantStore(existing: storage)
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        let vault = ScopeKeyVault()
        grantStores[handle] = store
        scopeVaults[handle] = vault
        return (store, vault)
    }

    /// Drop the grant surface for a handle on close. The vault is
    /// discarded with all its in-memory mode-1 keys.
    func dropGrantSurface(for handle: EstateHandle) {
        storages[handle] = nil
        grantStores[handle] = nil
        scopeVaults[handle] = nil
    }

    /// Bit 0 of a grant audit entry's bitmap value marks the grant as in
    /// force. A `.grantIssued` entry transitions the value from `.null`
    /// (the grant did not exist) to this bit set; a `.grantRevoked` entry
    /// transitions it from this bit set to `.bitmap(0)` (cleared). The bit
    /// lets the audit projection fold a grant's lifecycle while reusing
    /// the same `.bitmap` value shape `AuditBridge` uses for LocusKit-tier
    /// mutations, rather than introducing a bespoke value case.
    internal static let grantActiveBit: UInt64 = 1

    /// The custody token a `.grantRevoked` audit entry carries in `fieldPath`
    /// when the revoked grant's row could not be read after the revocation
    /// was written (GENIUSLOCUSKIT_SPEC § grant revocation order). It is not
    /// a custody-mode column token, so a reader can tell the audit entry's
    /// custody detail is missing rather than mistake it for a mode.
    static let unreadableGrantCustodyToken = "unreadable"

    /// Append a grant-lifecycle audit entry to the estate's unified log.
    ///
    /// Emits the `.grantIssued` / `.grantRevoked` entries, so an estate's audit
    /// chain records the grant lifecycle. The grant id goes in `rowID` and the
    /// custody-mode token in `fieldPath`; the active-bit state transition goes in
    /// `before` / `after`. Tier is `.locus`: grants persist in the
    /// estate's primary (LocusKit-backed) storage. The HLC is drawn from the
    /// estate's audit-log generator with `now` as the physical floor, so a
    /// grant entry orders on the same clock as the estate's other entries drawn
    /// from that generator;
    /// `verifyAuditChain` sorts by HLC, so the appended entry cannot break
    /// the chain. An exhausted generator throws
    /// `GeniusLocusKitError.counterExhausted` and nothing is appended.
    ///
    /// Durable append through the same substrate `AuditEvent` pipeline
    /// `appendSensitivityAuditEntry` uses (GeniusLocusKit+appendSensitivityAuditEntry.swift):
    /// a synthetic (non-drawer) event whose bitmap slots carry the
    /// `before`/`after` values via `SyntheticAuditValueCodec`
    /// (AuditBridge.swift) rather than real bitmap-column state, decoded
    /// back into a `UnifiedAuditEntry` by `AuditBridge`'s synthetic-verb
    /// path. `storage.auditLog` is the estate's durable, O(N)-bounded audit store,
    /// so this append adds one row rather than an in-memory G-Set entry. Awaited
    /// (not fire-and-forget): a failed durable append on
    /// this security-relevant write path must surface to the caller, not
    /// be silently dropped (issueGrant / revokeGrant are `async throws`, so the
    /// throw propagates to the caller).
    internal func appendGrantAuditEntry(
        verb: UnifiedAuditVerb,
        grantID: UUID,
        custodyToken: String,
        before: UnifiedAuditValue,
        after: UnifiedAuditValue,
        handle: EstateHandle,
        now: Date
    ) async throws {
        let storage = try openStorage(handle)
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        // The stamp comes from the estate's one audit-log generator (SUBSTRATETYPES_SPEC I-28).
        let hlc = try await drawEstateAuditStamp(try estate(for: handle), nowMillis: EpochMillis.from(now))
        let (beforeKind, beforePayload) = SyntheticAuditValueCodec.encode(before)
        let (afterKind, afterPayload) = SyntheticAuditValueCodec.encode(after)
        let event = AuditEvent(
            estateUuid: handle.estateUUID,
            rowId: grantID,
            hlc: hlc,
            verb: verb.rawValue,
            beforeBitmaps: (adjective: beforePayload, operational: 0, provenance: beforeKind),
            afterBitmaps: (adjective: afterPayload, operational: 0, provenance: afterKind),
            beforeLatticeAnchor: nil,
            afterLatticeAnchor: SubstrateTypes.LatticeAnchor(udcCode: 0, qidPointer: 0),
            actor: "grant-audit",
            reason: custodyToken
        )
        // A close, or a close and reopen, during the stamp draw: append
        // nothing to the earlier open's audit log.
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        try await storage.auditLog.append(event)
    }
}
