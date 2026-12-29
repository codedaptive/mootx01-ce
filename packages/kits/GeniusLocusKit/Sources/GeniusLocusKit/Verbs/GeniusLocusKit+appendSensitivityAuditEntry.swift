// GeniusLocusKit+appendSensitivityAuditEntry.swift
//
// Every sensitivity grant, denial, manual revocation, and read served under
// an active grant is written to UnifiedAuditLog with tier, grant id, and time.
//
// Follows the grant-lifecycle audit seam (`issueGrant`/`revokeGrant`, each in
// its own file, and `appendGrantAuditEntry` in GeniusLocusKit+GrantSurface.swift): same
// non-drawer-scoped audit entry shape (a synthetic id in `rowID`, a
// descriptive token in `fieldPath`), same HLC stamp: drawn from the estate's
// audit-log generator, with `now` as its physical floor.
// Entries are durably appended through `storage.auditLog` (LocusKit's
// audit machinery) and are visible via `auditLog(for:)`, which reads
// back through `AuditBridge`'s synthetic-verb path (AuditBridge.swift).
// The five public methods (each in its own `GeniusLocusKit+record<Name>.swift`
// file) are `async throws` and await that
// append directly. A missing durable storage, a missing open estate, an
// exhausted stamp generator or a failed write surfaces to the caller
// instead of being dropped.
// Uses the sensitivity-unlock verbs
// (`sensitivityGrantIssued`/`Denied`/`Revoked`/`sensitivityReadUnderGrant`),
// not the federation-reserved `grantIssued`/`grantRevoked` (deliberately
// different verbs; see the `UnifiedAuditVerb` doc comment in Audit/UnifiedAuditVerb.swift).
//
// Uses `AdjectiveSensitivity` (LocusKit) for the tier rather than a new
// GeniusLocusKit- or AriaMcpKit-level type: `.restricted`/`.secret` already
// exist there, and GeniusLocusKit must not depend on AriaMcpKit (which sits
// ABOVE it in the kit topology) for a tier vocabulary this kit can express
// with an existing LocusKit type.
//
// Public (unlike the internal `appendGrantAuditEntry`) for AriaMcpKit's
// read-path callers and the future `EstateUnlockAuditSink`, not internal
// GeniusLocusKit logic. The sink's lifecycle and suppression wiring follows
// in AriaMcpKit. Five narrow, purpose-built methods
// rather than one generic "append any entry" method, so the audit log's
// integrity guarantees are not weakened by an unconstrained append surface.
//
// No expiry verb: expiry is passive per out-of-band sensitivity grants — the issued record's
// `afterValue` carries its own expiry timestamp (epoch-ms, `.integer`), so
// expiry is derivable from the log without a dedicated expiry-time writer.

import Foundation
import LocusKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Shared append helper for the four `recordSensitivityGrant*` methods
    /// and `recordSensitivityReadUnderGrant` (each in its own file).
    ///
    /// Write a sensitivity audit entry to the durable audit log.
    /// These are synthetic events (not drawer mutations) — `before` /
    /// `after` are encoded into the event's bitmap slots via
    /// `SyntheticAuditValueCodec` (AuditBridge.swift) rather than real
    /// per-column bitmap state, and `AuditBridge`'s synthetic-verb path
    /// decodes them back on read. The `reason` field carries the
    /// fieldPath (tier token) so the entry is self-describing.
    ///
    /// Awaited, not fire-and-forget: this is a security-relevant write
    /// path (out-of-band sensitivity grants requires every grant, denial, revocation, and
    /// read-under-grant to land in the audit log), so a failed durable
    /// append must surface to the caller as a thrown error rather than
    /// being silently dropped by an unstructured `Task { try? … }`. The
    /// five public methods are `async throws` so the error
    /// propagates to the caller.
    func appendSensitivityAuditEntry(
        verb: UnifiedAuditVerb,
        rowID: UUID,
        fieldPath: String,
        before: UnifiedAuditValue,
        after: UnifiedAuditValue,
        handle: EstateHandle,
        now: Date
    ) async throws {
        // The registry is the open check: a stale or mid-close handle throws
        // `estateNotOpen`. Only an open handle without retained storage
        // reaches the storage refusal.
        let estate = try estate(for: handle)
        guard let storage = storages[handle] else {
            throw GeniusLocusKitError.underlyingEstateFailure(
                reason: "no durable storage for the sensitivity audit row"
            )
        }
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        // The stamp comes from the estate's one audit-log generator (SUBSTRATETYPES_SPEC I-28).
        let hlc = try await drawEstateAuditStamp(estate, nowMillis: EpochMillis.from(now))
        let (beforeKind, beforePayload) = SyntheticAuditValueCodec.encode(before)
        let (afterKind, afterPayload) = SyntheticAuditValueCodec.encode(after)
        let event = AuditEvent(
            estateUuid: handle.estateUUID,
            rowId: rowID,
            hlc: hlc,
            verb: verb.rawValue,
            beforeBitmaps: (adjective: beforePayload, operational: 0, provenance: beforeKind),
            afterBitmaps: (adjective: afterPayload, operational: 0, provenance: afterKind),
            beforeLatticeAnchor: nil,
            afterLatticeAnchor: SubstrateTypes.LatticeAnchor(udcCode: 0, qidPointer: 0),
            actor: "sensitivity-audit",
            reason: fieldPath
        )
        // A close, or a close and reopen, during the stamp draw: append
        // nothing to the earlier open's audit log.
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        try await storage.auditLog.append(event)
    }
}
