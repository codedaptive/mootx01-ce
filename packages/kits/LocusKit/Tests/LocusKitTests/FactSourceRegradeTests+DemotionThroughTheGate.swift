import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    // MARK: The demotion goes through the write gate (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts)

    @Test("a held fact's demotion is admitted by the gate and writes the event the direct writer wrote: verb, bitmaps with the floor, anchors, actor and reason byte for byte, before the re-grade event; the floor repair still finds it")
    func heldDemotionThroughTheGateKeepsItsEventBytes() async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        let prior = try await addAccepted(f, Self.acceptedID)
        let before = try await row(f.storage, "kg_facts", Self.acceptedID)
        let priorSource = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.restricted), now: filedAt)
        let source = try await row(f.storage, "drawers", f.source.id)
        let stored = try await row(f.storage, "kg_facts", Self.acceptedID)
        let demotion = try await demotionEvents(f.estate, Self.acceptedID)
        let regrade = try await regradeEvents(f.estate, Self.acceptedID)
        #expect(demotion.count == 1 && regrade.count == 1)
        guard let event = demotion.first, let next = regrade.first else { return }
        let provenance = bits(before, "provenanceBitmap")
        let floored = bits(stored, "operationalBitmap")
        // The floor the demotion records is the accepted access, per field
        // (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor, Demoted).
        #expect(KGFact.accessFloor(operational: floored) == prior & FactSourceRegrade.accessMask)
        #expect(floored & KGFact.accessFloorPerFieldMask != 0)
        #expect(floored & ~KGFact.accessFloorMask == bits(before, "operationalBitmap") & ~KGFact.accessFloorMask)
        #expect(event.verb == "contestFromSourceRegrade")
        #expect(event.beforeBitmaps?.adjective == prior)
        #expect(event.beforeBitmaps?.operational == bits(before, "operationalBitmap"))
        #expect(event.beforeBitmaps?.provenance == provenance)
        #expect(event.afterBitmaps.adjective == (prior & ~63) | Int64(RowState.contested.rawValue))
        #expect(event.afterBitmaps.operational == floored)
        #expect(event.afterBitmaps.provenance == provenance)
        #expect(event.beforeLatticeAnchor == sourceAnchor(source) && event.afterLatticeAnchor == sourceAnchor(source))
        #expect(event.actor == next.actor)
        #expect(event.reason == FactSourceRegrade.demotionReason(sourceID: f.source.id, prior: priorSource,
                                                                 after: bits(source, "adjectiveBitmap")))
        #expect(event.rowId == RowKeyDerivation.deterministicRowKey(from: Self.acceptedID))
        // The gate's content ID, which only the gate assigns here: the direct
        // writer gave the demotion a random ID.
        #expect(event.eventID == AuditGate.contentID(estateUuid: event.estateUuid, rowId: event.rowId, hlc: event.hlc,
            verb: "contestFromSourceRegrade", after: event.afterBitmaps, afterAnchor: sourceAnchor(source)))
        #expect(event.hlc < next.hlc, "the demotion precedes the re-grade")
        #expect(next.beforeBitmaps?.adjective == event.afterBitmaps.adjective
                && next.beforeBitmaps?.operational == floored, "the re-grade starts where the demotion ends")
        // The floor repair finds the demotion by its name: with the floor
        // recorded whole (bit 36 clear), it keeps
        // the floor whole rather than re-deriving it against the source.
        var whole = stored.values
        whole["operationalBitmap"] = .bitmap(floored & ~KGFact.accessFloorPerFieldMask)
        let repair = try await LaxFactRegrade.reDerivedFloor(fact: StorageRow(values: whole), source: source, trail: [],
                                                             auditLog: f.storage.auditLog)
        #expect(repair.floor == FactSourceRegrade.withoutI22(prior & FactSourceRegrade.accessMask))
        #expect(!repair.fellBack && repair.cleared.isEmpty)
    }

    @Test("an arriving accepted fact's demotion is admitted by the gate and writes the event the direct writer wrote: the sent bitmap before, the row as filed after, the source's anchor, the inbound actor and the arrival reason")
    func arrivalDemotionThroughTheGateKeepsItsEventBytes() async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        _ = try await addAccepted(f, Self.acceptedID)
        var sent = try await record(f.storage, "kg_facts", Self.acceptedID)
        let arriving = "00000000-0000-4000-8000-00000000f0c1"
        sent["id"] = .text(arriving)
        let sentBits = bits(StorageRow(values: sent), "adjectiveBitmap")
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.elevated), now: filedAt)
        _ = try await SensitivityFilteredStorage(wrapping: f.storage, now: TestInstant.clock).rowStore.insertSync(table: "kg_facts", values: sent)
        let source = try await row(f.storage, "drawers", f.source.id)
        let stored = try await row(f.storage, "kg_facts", arriving)
        let demotion = try await demotionEvents(f.estate, arriving)
        #expect(demotion.count == 1)
        guard let event = demotion.first else { return }
        #expect(event.verb == "contestFromSourceRegrade")
        #expect(event.beforeBitmaps?.adjective == sentBits)
        #expect(event.beforeBitmaps?.operational == bits(stored, "operationalBitmap"))
        #expect(event.beforeBitmaps?.provenance == bits(stored, "provenanceBitmap"))
        #expect(event.afterBitmaps.adjective == bits(stored, "adjectiveBitmap"))
        #expect(event.afterBitmaps.adjective & 63 == Int64(RowState.contested.rawValue))
        #expect(event.afterBitmaps.operational == bits(stored, "operationalBitmap"))
        #expect(event.afterBitmaps.provenance == bits(stored, "provenanceBitmap"))
        #expect(event.beforeLatticeAnchor == sourceAnchor(source) && event.afterLatticeAnchor == sourceAnchor(source))
        #expect(event.actor == FactSourceRegrade.inboundActor)
        #expect(event.reason == FactSourceRegrade.demotionReason(sourceID: f.source.id, prior: nil, after: 0))
        // The gate's content ID: the direct writer gave the demotion a random ID.
        #expect(event.eventID == AuditGate.contentID(estateUuid: event.estateUuid, rowId: event.rowId, hlc: event.hlc,
            verb: "contestFromSourceRegrade", after: event.afterBitmaps, afterAnchor: sourceAnchor(source)))
    }

    @Test("the gated demotion refuses what the gate cannot admit: an edge the table refuses, a trust raw off its scale, and a change outside the declared slots")
    func gatedDemotionRefusesWhatTheGateCannotAdmit() throws {
        let accepted = Int64(RowState.accepted.rawValue) | (Int64(Trust.canonical.rawValue) << 18)
        let contested = (accepted & ~63) | Int64(RowState.contested.rawValue)
        func demote(_ before: (Int64, Int64, Int64), _ after: (Int64, Int64, Int64)) throws -> AuditEvent {
            try FactSourceRegrade.demotionEvent(estateUuid: UUID(), factID: Self.acceptedID,
                hlc: HLC(physicalTime: 1, logicalCount: 0, nodeID: 0), before: before, after: after,
                anchor: SubstrateTypes.LatticeAnchor(udcCode: 1, qidPointer: 0), actor: "t", reason: "r")
        }
        // The gate registers the re-grade's name for mutate and the demotion's
        // name for contest, and no other verb.
        #expect(AuditGate.recordedEventNames[.mutate] == [FactSourceRegrade.verb])
        #expect(AuditGate.recordedEventNames[.contest] == [FactSourceRegrade.demotionVerb])
        #expect(Set(AuditGate.recordedEventNames.keys) == [.contest, .mutate])
        // Admitted: the state and the floor move, the reason and name are kept.
        let floor = FactSourceRegrade.recordingFloor(0, access: accepted & FactSourceRegrade.accessMask)
        let event = try demote((accepted, 0, 7), (contested, floor, 7))
        #expect(event.verb == FactSourceRegrade.demotionVerb && event.reason == "r")
        #expect(event.afterBitmaps == (contested, floor, 7))
        // Tombstoned before: the table has no (tombstoned, contest) edge.
        let tombstoned = (accepted & ~63) | Int64(RowState.tombstoned.rawValue)
        #expect(throws: LocusKitError.self) { try demote((tombstoned, 0, 7), (contested, 0, 7)) }
        // Trust raw 9 is off the basis scale (0-6). The refusal names neither
        // the fact nor the value: on an arrival both come from the peer.
        do {
            _ = try demote((accepted, 0, 7), ((contested & ~(63 << 18)) | (9 << 18), 0, 7))
            Issue.record("expected a refusal")
        } catch LocusKitError.invalidContent(let detail) {
            #expect(detail == "an accepted kg_facts row cannot be demoted: the write gate refuses an illegal value for field trust")
            #expect(!detail.contains(Self.acceptedID) && !detail.contains("9"))
        }
        // Provenance has no slot in the demotion vocabulary.
        #expect(throws: LocusKitError.self) { try demote((accepted, 0, 7), (contested, 0, 8)) }
        // Operational bits outside the floor slot are not written.
        #expect(throws: LocusKitError.self) { try demote((accepted, 0, 7), (contested, 1 << 15, 7)) }
    }
}
