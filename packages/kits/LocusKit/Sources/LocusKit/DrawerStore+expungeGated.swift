// DrawerStore+expungeGated.swift
//
// `expungeGated`: the gated expunge of one drawer.
// `expungeGated` is one function of 449 lines with its doc comment; it stays whole
// under the small-files conversion's no-logic-change rule.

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
    /// Lineage-wide expunge: tombstone the target drawer and every
    /// version sharing its lineageID that was never accepted and whose
    /// state transition the gate admits. The lineage chain is read inside
    /// the expunge's transaction, so a sibling filed before it commits is
    /// walked (LOCUSKIT_SPEC § 5 B-8b). For each admitted member: set state to
    /// Tombstoned with dreaming_recalc_required (bit 26), zero the content blob,
    /// stamp tombstonedAt, and record the drawer id in the erasure ledger
    /// unless the ledger holds it in any spelling.
    /// Already-tombstoned siblings have their content re-zeroed and
    /// erasure ledger entry ensured but are not re-gated.
    ///
    /// The caller's unlock is `sensitivityCeiling` (LOCUSKIT_SPEC § B-8c). The
    /// target's stored tier is read inside the transaction,
    /// read up (`AdjectiveSensitivity.upward(raw:)`: an off-tier raw counts as
    /// the next tier above it, so 40 is secret). A target above the unlock is
    /// skipped: nothing is written, its lineage is not walked, and the outcome
    /// reports `skippedAboveUnlock == 1` with no error. Reading the tier in the
    /// same transaction that writes the tombstone means a tier raised by a
    /// write that commits first is seen.
    ///
    /// When `exportableOnly` is true (the caller's exportable-only posture,
    /// part of its unlock), the target's exportability is read from the same
    /// row after the tier check: a target that is not public is skipped the
    /// same way and reported as `skippedNotExportable == 1`.
    ///
    /// LOCUSKIT_SPEC § S-3 protects the row: a target
    /// within the unlock that was ever accepted (accepted now, operational bit
    /// 31, or an accepted state in its audit trail) throws
    /// `LocusKitError.disciplineViolation` with reason
    /// `everAcceptedExpungeRefusal` and nothing is written. Leaving accepted by
    /// contest, supersede or withdraw does not open the tombstone. No caller
    /// can waive this: no row-level owner erase exists.
    ///
    /// Otherwise routes the target drawer through `AuditGate.admit` (the
    /// primary audit event). Lineage siblings are filtered by four checks in
    /// order. First, the unlock: a sibling whose tier, read up, exceeds
    /// `sensitivityCeiling` is skipped without reaching `AuditGate.admit` and
    /// counted in `ExpungeOutcome.skippedAboveUnlock`, never named; under
    /// `exportableOnly`, a sibling within the tier that is not public is
    /// skipped the same way and counted in
    /// `ExpungeOutcome.skippedNotExportable`, never named. Second, a
    /// sibling whose id is not a UUID has no audit row key and is refused
    /// (LOCUSKIT_SPEC § 5 B-8b). Third, a sibling that was ever accepted is refused
    /// (S-3, the same reading as the target). Fourth, the audit gate: a
    /// sibling it refuses (only a corrupt row, a forbidden combination) is
    /// refused the same way. The target is tombstoned whatever its siblings'
    /// outcome. A skipped or refused sibling is left byte-identical: no content
    /// write, no state write, no audit append, no erasure-ledger record.
    /// Refused sibling ids are carried in `ExpungeOutcome.refusedSiblingIDs`
    /// so the caller can detect a partial tombstone; the walk continues over
    /// the remaining members. The target and every scrubbed sibling are listed
    /// in `ExpungeOutcome.scrubbedIDs`.
    ///
    /// When `sealAudit` is `true` (default), the audit event for the
    /// target drawer is appended atomically inside the transaction and
    /// the outcome's `auditEvent` is nil. When `false`, the event is
    /// carried in the outcome for deferred sealing by the GLK
    /// orchestration path (§B-2a). A skipped target produces no event.
    @discardableResult
    public func expungeGated(
        drawerId: String,
        changedBy: String,
        reason: String? = nil,
        now: Date,
        sealAudit: Bool = true,
        sensitivityCeiling: AdjectiveSensitivity = .secret,
        exportableOnly: Bool = false
    ) async throws -> ExpungeOutcome {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        try Self.validateNonEmpty(changedBy, label: "changedBy")

        let hasCanonicalValues = try await storage.currentSchemaVersion(
            for: FactCanonicalValueStore.schemaDeclaration.kitID) > 0
        let nowMillis = EpochMillis.from(now)
        let stamp = try hlc.stamp(now: nowMillis)
        let rowUuid = try Self.requireUuid(drawerId, label: "drawerId")
        let estate = estateUuid
        let vocab = vocabulary

        // ──────────────────────────────────────────────────────────────
        // Quis custodiet ipsos custodes? Who watches the watchmen's
        // bitmaps? The SwiftSyntax Guardian does — maintainer tooling.
        //
        // Same stateSlot legalValues as mutateState — duplicates the
        // State enum raws. Test backstop: GuardianPairParityTests.
        //
        // @guardian-pair: drawerstore-expunge-state DrawerStore.expungeGated.stateSlot.legalValues <-> State.allCases (raw set equality)
        // ──────────────────────────────────────────────────────────────
        let stateSlot = FieldSlot(column: .adjective, shift: 0, width: 6,
                                  label: "state",
                                  legalValues: [0, 1, 2, 3, 16, 17, 18, 19, 32, 33])
        // The adjective flags slot is width 3, spanning bits 24-26. Bit 24 =
        // state_extension (§2.9 C2); bit 25 = lineage_clustering; bit 26 =
        // dreaming_recalc_required. Expunge sets bit 26 within the slot (the
        // third bit of the 3-bit field, raw value 0b100) while preserving bits
        // 24-25.
        let flagsSlot = FieldSlot(column: .adjective, shift: 24, width: 3,
                                  label: "flags")

        let (capturedEvent, refusedSiblingIds, scrubbedIds, skippedAboveUnlock, skippedNotExportable): (AuditEvent?, [String], [String], Int, Int) = try await sourceTransaction(isolation: .serializable, now: now) { txn in
            // ── Step 1: gate and scrub the target drawer ──
            let row = try await LocusID.preferredRow(table: "drawers", id: drawerId, rows: txn.rowStore)
            guard let row else {
                throw LocusKitError.drawerNotFound(id: drawerId)
            }
            let priorBitmap = Self.int64(row["adjectiveBitmap"])
            let priorOperational = Self.int64(row["operationalBitmap"])
            let priorProvenance = Self.int64(row["provenance"])
            let prior = BitmapFields(
                adjective: UInt64(bitPattern: priorBitmap),
                operational: UInt64(bitPattern: priorOperational),
                provenance: UInt64(bitPattern: priorProvenance)
            )
            let anchor = SubstrateTypes.LatticeAnchor.udc(Self.string(row["udcCode"]))

            // The caller's unlock (LOCUSKIT_SPEC § B-8c). The
            // target's tier is read from the row this transaction will replace
            // and read up, so an off-tier raw (say 40) counts as secret and a
            // tier raised by a write that committed first is seen. A target
            // above the unlock is skipped and counted: no write, no lineage
            // walk, no error. The check runs before S-3, so a skipped record
            // tells the caller nothing about its acceptance history.
            let targetTier = AdjectiveSensitivity.upward(
                raw: BitField.extractField(priorBitmap, shift: 6, width: 6))
            if targetTier.rawValue > sensitivityCeiling.rawValue {
                return (nil, [], [], 1, 0)
            }
            // The exportable-only posture is part of the caller's unlock: a
            // target that is not public (exportability bits 12-17 not exactly
            // 32, so an off-scale raw counts as private) is skipped and
            // counted the same way, read from the same row in the same
            // transaction. The ARIA door has already answered a non-public
            // target as not found; this check closes the window in which a
            // write that commits first makes it private.
            if exportableOnly && !Self.isPublic(adjective: priorBitmap) {
                return (nil, [], [], 0, 1)
            }

            // LOCUSKIT_SPEC § S-3 protects the row: a drawer that was ever
            // accepted is refused before the gate, inside this transaction, so
            // an accept or an exit from accepted that commits first is seen.
            // A tombstoned target skips the check and meets the gate's own refusal.
            let priorState = BitField.extractField(priorBitmap, shift: 0, width: 6)
            if priorState != Int64(State.tombstoned.rawValue),
               try await Self.wasEverAccepted(adjective: priorBitmap, operational: priorOperational,
                                              rowID: rowUuid, auditLog: txn.auditLog) {
                throw LocusKitError.disciplineViolation(
                    from: Int(priorState), to: Int(State.tombstoned.rawValue),
                    reason: Self.everAcceptedExpungeRefusal)
            }

            // Preserve bits 24-25 of the prior flags; set bit 26 (which
            // is the third bit of the 3-bit slot, raw value 0b100).
            let priorFlagsValue = BitField.extractField(priorBitmap, shift: 24, width: 3)
            let newFlagsValue = (priorFlagsValue & 0b011) | 0b100

            let result = AuditGate.admit(
                estateUuid: estate,
                rowId: rowUuid,
                nounType: .drawer,
                verb: .tombstone,
                prior: prior,
                priorLatticeAnchor: anchor,
                writes: [
                    FieldWrite(slot: stateSlot, value: Int64(State.tombstoned.rawValue)),
                    FieldWrite(slot: flagsSlot, value: newFlagsValue),
                ],
                afterLatticeAnchor: anchor,
                vocabulary: vocab,
                hlc: stamp,
                actor: changedBy,
                event: nil,
                reason: reason
            )
            let event: AuditEvent
            switch result {
            case .success(let e): event = e
            case .failure(let v):
                throw LocusKitError.invalidContent("expunge rejected by gate: \(v)")
            }

            // Materialized projection: write the merged adjective
            // snapshot, zero the content blob, stamp tombstonedAt. The
            // content-derived columns (ssc_facts, subject trio) are NULLed
            // and the content-derived bits cleared
            // in the same statement (destruction contract, cookbook §2.4.1).
            let clearedOp = priorOperational & ~DrawerFeatureFlags.clearedOnContentWrite
            _ = try await txn.rowStore.update(
                table: "drawers",
                values: Self.withClearedRepresentation([
                    "adjectiveBitmap": .bitmap(event.afterBitmaps.adjective),
                    "operationalBitmap": .bitmap(clearedOp),
                    "content": .text(""),
                    "tombstonedAt": .timestamp(now),
                ]),
                where: .eq(Column(table: "drawers", name: "id"), .text(Self.string(row["id"]))) // id-binding: stored-row key
            )
            try await refreshContentFingerprint(drawerId: drawerId, txn: txn)
            if hasCanonicalValues {
                try await FactCanonicalValueStore.deleteForSource(drawerId, rowStore: txn.rowStore)
            }

            // ── Vague deletion cascade (§5.3) ─────────────────────────────────
            // If the tombstoned drawer was a vague item (bit 20 set in the PRIOR
            // operational bitmap), clear `representedByVague` (bit 21) on every
            // constituent in the same transaction. One level per death — does not
            // recurse into nested vague hierarchies.
            if (priorOperational & DrawerFeatureFlags.isVague.rawValue) != 0 {
                let tunnelRows = try await txn.rowStore.query(
                    table: "tunnels",
                    where: .and([
                        .idEq(Column(table: "tunnels", name: "sourceDrawerId"), drawerId),
                        .eq(Column(table: "tunnels", name: "label"),
                            .text("_consolidated_from")),
                        .isNull(Column(table: "tunnels", name: "tombstonedAt"))
                    ]),
                    orderBy: [], limit: nil, offset: nil
                )
                for tr in tunnelRows where LocusID.key(Self.string(tr["sourceDrawerId"])).utf8.elementsEqual(LocusID.key(drawerId).utf8) {
                    guard let constituentId = Self.optString(tr["targetDrawerId"]) else {
                        continue
                    }
                    // The edge names one spelling; the representation mark
                    // belongs to every physical constituent copy it resolves.
                    let constituents = try await txn.rowStore.query(table: "drawers",
                        where: .idEq(Column(table: "drawers", name: "id"), constituentId),
                        orderBy: [OrderClause(column: Column(table: "drawers", name: "id"), direction: .ascending)],
                        limit: nil, offset: nil, columns: ["id", "operationalBitmap"])
                    for cr in constituents {
                        guard let storedID = LocusID.storageText(cr["id"]),
                              LocusID.key(storedID).utf8.elementsEqual(LocusID.key(constituentId).utf8) else { continue }
                        let constituentOp = Self.int64(cr["operationalBitmap"])
                        let clearedConstituent = constituentOp & ~DrawerFeatureFlags.representedByVague.rawValue
                        _ = try await txn.rowStore.update(
                            table: "drawers",
                            values: ["operationalBitmap": .bitmap(clearedConstituent)],
                            where: .eq(Column(table: "drawers", name: "id"), .text(storedID)) // id-binding: stored-row key
                        )
                    }
                }
            }
            // ── End vague deletion cascade ────────────────────────────────────

            // Record the head drawer in the erasure ledger under the stored
            // row's id, as the Rust port does: a mixed-case caller spelling
            // would be missed by a peer's write sent in upper or lower case,
            // since R-7 reads only the sent id's exact, upper and lower forms.
            try await LocusErasureLedger.recordErasure(
                rowStore: txn.rowStore,
                drawerId: Self.string(row["id"]),
                erasedHlc: stamp
            )

            // ── Step 2: walk every lineage sibling and other physical spelling ──
            // Include rows in the target's other shared-lookup spellings even
            // when they carry another lineage. Exclude only the row scrubbed
            // above; each found copy must pass the sibling guards, not a wide
            // UPDATE. Both reads share this transaction (LOCUSKIT_SPEC § 5 B-8b).
            // The unlock check runs first; a sibling above the caller's unlock
            // is left untouched without reaching the gate or the re-zero, and
            // is counted, not named. A sibling within the unlock that has no UUID
            // id, or that was ever accepted (S-3), is refused; the rest are
            // evaluated by the gate: admitted siblings are scrubbed, refused
            // siblings are left untouched and collected for the outcome.
            let lineageIds = try await Self.lineageChain(for: drawerId, in: txn.rowStore)
            let copies = try await txn.rowStore.query(table: "drawers",
                where: .idEq(Column(table: "drawers", name: "id"), drawerId),
                orderBy: [OrderClause(column: Column(table: "drawers", name: "id"), direction: .ascending)],
                limit: nil, offset: nil, columns: ["id"])
            var seen: Set<Data> = [Data(Self.string(row["id"]).utf8)]
            let siblingIds = (lineageIds + copies.map { Self.string($0["id"]) })
                .filter { seen.insert(Data($0.utf8)).inserted }
            var refused: [String] = []
            var scrubbed: [String] = [Self.string(row["id"])]
            var skipped = 0
            var skippedNotPublic = 0
            for siblingId in siblingIds {
                let sibRows = try await txn.rowStore.query(
                    table: "drawers",
                    where: .eq(Column(table: "drawers", name: "id"), .text(siblingId)) // id-binding: stored-row key from sibling selection
                )
                guard let sibRow = sibRows.first else { continue }

                let sibBitmap = Self.int64(sibRow["adjectiveBitmap"])
                let sibState = BitField.extractField(sibBitmap, shift: 0, width: 6)

                // The caller's unlock (§ B-8c): a sibling whose tier, read up
                // (an off-tier raw is never read as normal), exceeds the
                // caller's unlock is skipped: left byte-identical (no content
                // write, no state write, no audit append, no erasure-ledger
                // entry) and counted, never named. A caller bounded at
                // .elevated cannot tombstone rows above that tier through the
                // lineage cascade, even when the target is within its unlock.
                let sibTier = AdjectiveSensitivity.upward(
                    raw: BitField.extractField(sibBitmap, shift: 6, width: 6))
                if sibTier.rawValue > sensitivityCeiling.rawValue {
                    skipped += 1
                    continue
                }
                // The exportable-only posture (§ B-8c): under it, a sibling
                // within the tier that is not public is skipped the same way,
                // left byte-identical and counted, never named. Checked before
                // the already-tombstoned re-zero, as the tier is.
                if exportableOnly && !Self.isPublic(adjective: sibBitmap) {
                    skippedNotPublic += 1
                    continue
                }

                if sibState == Int64(State.tombstoned.rawValue) {
                    // Already tombstoned — just ensure content is empty
                    // (and the content-derived columns and bits with it).
                    let sibOpBitmap = Self.int64(sibRow["operationalBitmap"])
                    let sibClearedOp = sibOpBitmap & ~DrawerFeatureFlags.clearedOnContentWrite
                    _ = try await txn.rowStore.update(
                        table: "drawers",
                        values: Self.withClearedRepresentation([
                            "content": .text(""),
                            "operationalBitmap": .bitmap(sibClearedOp),
                        ]),
                        where: .eq(Column(table: "drawers", name: "id"), .text(siblingId)) // id-binding: stored-row key from sibling selection
                    )
                    try await refreshContentFingerprint(drawerId: siblingId, txn: txn)
            if hasCanonicalValues {
                try await FactCanonicalValueStore.deleteForSource(siblingId, rowStore: txn.rowStore)
            }
                } else {
                    // Gate the sibling through the state machine. A sibling
                    // whose id is not a UUID has no audit row key, so it can be
                    // neither gated nor checked for S-3 in its trail: it is
                    // refused, left byte-identical and reported, and the
                    // target is still erased (LOCUSKIT_SPEC § 5 B-8b).
                    guard let sibUuid = UUID(uuidString: siblingId) else {
                        refused.append(siblingId)
                        continue
                    }
                    let sibOperational = Self.int64(sibRow["operationalBitmap"])
                    // LOCUSKIT_SPEC § S-3 protects the row: a sibling that was
                    // ever accepted is refused like an accepted one, left
                    // byte-identical and reported in refusedSiblingIDs.
                    if try await Self.wasEverAccepted(adjective: sibBitmap, operational: sibOperational,
                                                      rowID: sibUuid, auditLog: txn.auditLog) {
                        refused.append(siblingId)
                        continue
                    }
                    let sibProvenance = Self.int64(sibRow["provenance"])
                    let sibPrior = BitmapFields(
                        adjective: UInt64(bitPattern: sibBitmap),
                        operational: UInt64(bitPattern: sibOperational),
                        provenance: UInt64(bitPattern: sibProvenance)
                    )
                    let sibAnchor = SubstrateTypes.LatticeAnchor.udc(
                        Self.string(sibRow["udcCode"]))
                    let sibFlagsValue = BitField.extractField(sibBitmap, shift: 24, width: 3)
                    let sibNewFlags = (sibFlagsValue & 0b011) | 0b100

                    // One tick per sibling, drawn from the actor's clock as
                    // the walk reaches it.
                    let sibStamp = try await self.drawAuditStamp(nowMillis: nowMillis)
                    let sibResult = AuditGate.admit(
                        estateUuid: estate,
                        rowId: sibUuid,
                        nounType: .drawer,
                        verb: .tombstone,
                        prior: sibPrior,
                        priorLatticeAnchor: sibAnchor,
                        writes: [
                            FieldWrite(slot: stateSlot, value: Int64(State.tombstoned.rawValue)),
                            FieldWrite(slot: flagsSlot, value: sibNewFlags),
                        ],
                        afterLatticeAnchor: sibAnchor,
                        vocabulary: vocab,
                        hlc: sibStamp,
                        actor: changedBy,
                        event: nil,
                        reason: "lineage expunge cascade from \(Self.string(row["id"]))"
                    )
                    if case .success(let sibEventWithReason) = sibResult {
                        // Gate accepted: update state bitmap, zero content, stamp.
                        // The content-derived bits clear
                        // alongside the content-derived columns (cookbook §2.4.1).
                        let sibClearedOp = sibOperational & ~DrawerFeatureFlags.clearedOnContentWrite
                        _ = try await txn.rowStore.update(
                            table: "drawers",
                            values: Self.withClearedRepresentation([
                                "adjectiveBitmap": .bitmap(sibEventWithReason.afterBitmaps.adjective),
                                "operationalBitmap": .bitmap(sibClearedOp),
                                "content": .text(""),
                                "tombstonedAt": .timestamp(now),
                            ]),
                            where: .eq(Column(table: "drawers", name: "id"), .text(siblingId)) // id-binding: stored-row key from sibling selection
                        )
                        try await refreshContentFingerprint(drawerId: siblingId, txn: txn)
            if hasCanonicalValues {
                try await FactCanonicalValueStore.deleteForSource(siblingId, rowStore: txn.rowStore)
            }
                        if sealAudit {
                            try await txn.auditLog.append(sibEventWithReason)
                        }
                    } else {
                        // Gate rejected the state transition. An
                        // ever-accepted sibling never reaches the gate (S-3
                        // check above), so this is the table's own refusal
                        // of any other state. A refused gate is
                        // a refusal, not a partial apply: the sibling is left
                        // byte-identical — no content write, no state write,
                        // no audit append, and no erasure-ledger record (the
                        // expunge scrubs a row in place and records it in the
                        // ledger, and the inbound sync seam refuses every
                        // write to a ledgered drawer,
                        // InboundSyncStorage.erasedDrawerWriteRefusal, so a
                        // ledger record alone would freeze an unscrubbed
                        // row). The refusal is carried to the caller via
                        // ExpungeOutcome.refusedSiblingIDs; the walk
                        // continues over the remaining lineage members.
                        refused.append(siblingId)
                        continue
                    }
                }

                // Record the scrubbed sibling in the erasure ledger: the
                // row is scrubbed in place above, and the ledger is what
                // the inbound sync seam reads to refuse writes to a
                // ledgered or tombstoned drawer
                // (InboundSyncStorage.erasedDrawerWriteRefusal). Skipped
                // (unlock) and refused (id, S-3, gate) siblings never reach
                // this point (they `continue` above), because a ledger
                // record would close an unscrubbed row to sync.
                try await LocusErasureLedger.recordErasure(
                    rowStore: txn.rowStore,
                    drawerId: siblingId,
                    erasedHlc: stamp
                )
                scrubbed.append(siblingId)
            }

            if sealAudit {
                try await txn.auditLog.append(event)
            }
            return (event, refused, scrubbed, skipped, skippedNotPublic)
        }

        return ExpungeOutcome(
            auditEvent: sealAudit ? nil : capturedEvent,
            refusedSiblingIDs: refusedSiblingIds,
            scrubbedIDs: scrubbedIds,
            skippedAboveUnlock: skippedAboveUnlock,
            skippedNotExportable: skippedNotExportable
        )
    }
}
