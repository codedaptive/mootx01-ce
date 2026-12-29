// DrawerStore+GatedCaptureBody.swift
//
// The gated write body shared by the capture-column mutations.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Build the `@Sendable` closure that performs the row INSERT and audit-gate
    /// work for a drawer capture, reading all actor-isolated state (HLC stamp,
    /// vocabulary, estate UUID) eagerly before the closure is constructed so
    /// the result is safe to call inside a `storage.transaction` block.
    ///
    /// This separation exists because `PersistenceKit` v1.0 does not support
    /// nested transactions (see PersistenceKit's `StorageTransaction.swift`: "No nested transactions.
    /// No savepoints in the protocol"). Callers that need a drawer INSERT to share a
    /// transaction with other storage writes (e.g. `addDrawerWithCascade`
    /// bundling successor, tunnel, predecessor flip and their audits) obtain
    /// this work body and execute it inside their one source transaction.
    /// The non-cascade path in `captureInTransaction` calls the same body with
    /// no predecessor; the gate validates and seals the genesis snapshot.
    ///
    /// `families` lets a batch pass the one fingerprint-families instance it
    /// built for all its drawers; nil builds one for this drawer.
    func gatedCaptureBody(
        _ d: Drawer, now: Date, families: EstateFingerprintFamilies? = nil
    ) throws -> @Sendable (any StorageTransaction) async throws -> Void {
        let rowUuid = try Self.requireUuid(d.id, label: "id")
        // All actor-isolated reads happen here, before the @Sendable closure
        // is formed.  HLC.send() both reads and mutates the actor-isolated
        // hybrid logical clock, so it must be called outside the closure.
        let estate = estateUuid
        let vocab = vocabulary
        let nowMillis = EpochMillis.from(now)
        let stamp = try hlc.stamp(now: nowMillis)

        // All declared slots across the three columns. Unlike a field
        // edit, the state slot is included: capture legitimately sets the
        // initial state via the gate's prior==nil branch.
        func writes(for column: FieldSlot.Column, from value: Int64) -> [FieldWrite] {
            Self.declaredSlots(for: column).map { slot in
                FieldWrite(slot: slot,
                           value: BitField.extractField(value, shift: slot.shift, width: slot.width))
            }
        }
        let allWrites =
            writes(for: .adjective, from: d.adjectiveBitmap) +
            writes(for: .operational, from: d.operationalBitmap) +
            writes(for: .provenance, from: d.provenance)
        // Carry the drawer's varied Q-ID into the sealed anchor (not just the
        // often-uniform UDC class) so the matrix O/T lanes get per-content signal.
        let anchor = SubstrateTypes.LatticeAnchor.udcQid(d.udcCode, qid: d.wikidataQID ?? "")
        let nowTs = now.timeIntervalSince1970
        let estateTag = estate.uuidString
        // Computed once, outside the @Sendable closure (Fingerprint256 is
        // Sendable, so it can cross into the closure below). Persisted at
        // capture time instead of recomputed on every fingerprintsCaptured/
        // fingerprintBitSeries call — see the `drawers.content_fingerprint` column
        // in LocusKitSchema.
        let fingerprint = (families ?? EstateFingerprintFamilies(estateUUID: estate.uuidString))
            .fingerprint(of: d)

        // The returned closure captures only Sendable values.  `Drawer` is
        // Sendable; all computed values above (UUID, Vocabulary, [FieldWrite],
        // LatticeAnchor, HLCTimestamp, Double, String) are Sendable.
        return { txn in
            _ = try await txn.rowStore.insert(
                table: "drawers", values: Self.drawerValues(d, fingerprint: fingerprint))
            let result = AuditGate.admit(
                estateUuid: estate, rowId: rowUuid, nounType: .drawer, verb: .capture,
                prior: nil, priorLatticeAnchor: nil, writes: allWrites,
                afterLatticeAnchor: anchor, vocabulary: vocab, hlc: stamp, actor: d.addedBy, event: nil, reason: nil)
            switch result {
            case .success(let e):
                try await txn.auditLog.append(e)
                emitGateAdmit(now: nowTs, estateTag: estateTag)
            case .failure(let v):
                emitGateReject(now: nowTs, estateTag: estateTag, reason: "\(v)")
                throw LocusKitError.invalidContent("capture rejected by gate: \(v)")
            }
        }
    }
}
