import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("raising a source's sensitivity raises its facts' access bits with one event per fact; lowering lowers them")
    func raiseThenLower() async throws {
        let f = try await fixture()
        var before: [String: StorageRow] = [:]
        for id in Self.regraded + Self.untouched { before[id] = try await row(f.storage, "kg_facts", id) }

        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.restricted), now: filedAt)
        let raised = try await row(f.storage, "drawers", f.source.id)
        for id in Self.regraded {
            let fact = try await row(f.storage, "kg_facts", id)
            #expect(bits(fact, "adjectiveBitmap") & FactSourceRegrade.accessMask == bits(raised, "adjectiveBitmap") & FactSourceRegrade.accessMask, "\(id): the access fields follow the source")
            #expect(bits(fact, "adjectiveBitmap") & ~FactSourceRegrade.accessMask == bits(before[id]!, "adjectiveBitmap") & ~FactSourceRegrade.accessMask, "\(id): every other bit kept")
            #expect(bits(fact, "adjectiveBitmap") & 63 == bits(before[id]!, "adjectiveBitmap") & 63, "\(id): state field kept")
            #expect(bits(fact, "operationalBitmap") & ~KGFact.accessFloorMask == bits(before[id]!, "operationalBitmap"), "\(id): review and operational bits kept")
            #expect(KGFact.accessFloor(operational: bits(fact, "operationalBitmap")) == FactSourceRegrade.laxestAccess,
                    "\(id): filed under the source's own access, so no field is floored")
            #expect(bits(fact, "provenanceBitmap") == bits(before[id]!, "provenanceBitmap"), "\(id): provenance kept")
            let regrade = try await regradeEvents(f.estate, id)
            #expect(regrade.count == 1, "\(id): one audit event")
            #expect(regrade.first?.beforeBitmaps?.adjective == bits(before[id]!, "adjectiveBitmap"))
            #expect(regrade.first?.afterBitmaps.adjective == bits(fact, "adjectiveBitmap"))
        }
        for id in Self.untouched {
            #expect(try await row(f.storage, "kg_facts", id).values == before[id]!.values, "\(id): unchanged")
            #expect(try await events(f.estate, id).isEmpty, "\(id): no event")
        }
        // Each event has its own HLC: the audit cursor is exclusive across ties.
        var stamps: [HLC] = []
        for id in Self.regraded { stamps += try await regradeEvents(f.estate, id).map(\.hlc) }
        #expect(Set(stamps.map { "\($0.physicalTime).\($0.logicalCount).\($0.nodeID)" }).count == stamps.count)

        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.normal), now: filedAt)
        for id in Self.regraded {
            let fact = try await row(f.storage, "kg_facts", id)
            #expect(bits(fact, "adjectiveBitmap") == bits(before[id]!, "adjectiveBitmap"), "\(id): lowered back")
            #expect(try await regradeEvents(f.estate, id).count == 2, "\(id): a second event")
        }
        for id in Self.untouched {
            #expect(try await row(f.storage, "kg_facts", id).values == before[id]!.values, "\(id): still unchanged")
        }
    }

    @Test("a trust re-grade reaches the facts the same way")
    func trustRegrade() async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.derived), now: filedAt)
        let source = try await row(f.storage, "drawers", f.source.id)
        for id in Self.regraded {
            let fact = try await row(f.storage, "kg_facts", id)
            #expect(bits(fact, "adjectiveBitmap") & FactSourceRegrade.accessMask == bits(source, "adjectiveBitmap") & FactSourceRegrade.accessMask)
            #expect(try await regradeEvents(f.estate, id).count == 1)
        }
        #expect(try await events(f.estate, Self.otherFact).isEmpty)
    }

    @Test("a re-grade event is admitted through the gate on verb mutate: one regradeFromSource event per fact, before and after as the row stored them, the gate's content ID, the source's anchor, and its own HLC")
    func regradeEventIsAdmittedThroughTheGateOnMutate() async throws {
        let f = try await fixture()
        let priorRow = try await row(f.storage, "kg_facts", Self.active)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.restricted), now: filedAt)
        let storedRow = try await row(f.storage, "kg_facts", Self.active)
        let source = try await row(f.storage, "drawers", f.source.id)
        #expect(bits(storedRow, "adjectiveBitmap") != bits(priorRow, "adjectiveBitmap"), "the fact was re-graded")

        let reEvents = try await regradeEvents(f.estate, Self.active)
        #expect(reEvents.count == 1, "exactly one regradeFromSource event for the fact")
        guard let event = reEvents.first else { return }
        #expect(event.verb == FactSourceRegrade.verb)
        #expect(event.rowId == RowKeyDerivation.deterministicRowKey(from: Self.active))
        #expect(event.beforeBitmaps?.adjective == bits(priorRow, "adjectiveBitmap"))
        #expect(event.beforeBitmaps?.operational == bits(priorRow, "operationalBitmap"))
        #expect(event.beforeBitmaps?.provenance == bits(priorRow, "provenanceBitmap"))
        #expect(event.afterBitmaps.adjective == bits(storedRow, "adjectiveBitmap"))
        #expect(event.afterBitmaps.operational == bits(storedRow, "operationalBitmap"))
        #expect(event.afterBitmaps.provenance == bits(storedRow, "provenanceBitmap"))
        #expect(event.beforeLatticeAnchor == sourceAnchor(source) && event.afterLatticeAnchor == sourceAnchor(source))
        // The gate issues the ID: it is the content ID of the event's own fields under the re-grade verb.
        #expect(event.eventID == AuditGate.contentID(estateUuid: event.estateUuid, rowId: event.rowId, hlc: event.hlc,
            verb: FactSourceRegrade.verb, after: event.afterBitmaps, afterAnchor: event.afterLatticeAnchor))

        // Each event has its own HLC across the facts this re-grade wrote.
        var stamps: [HLC] = []
        for id in Self.regraded { stamps += try await regradeEvents(f.estate, id).map(\.hlc) }
        #expect(Set(stamps).count == stamps.count, "every re-grade event has its own HLC")
    }

    @Test("a re-grade the gate refuses for a forbidden combination writes nothing: a merge that makes the fact secret and public (I-22) is refused with the re-grade's prefix, the row is unchanged, and no event is written")
    func regradeForbiddenCombinationIsRefusedByTheGate() async throws {
        let f = try await fixture()
        let priorRow = try await row(f.storage, "kg_facts", Self.otherFact)
        // Secret sensitivity (raw 48) and public exportability (raw 32): the
        // pair I-22 forbids. The default merge copies the source's access, and
        // no stored access holds that pair, so no real re-grade reaches it; the
        // merge is injected to reach the refusal.
        do {
            _ = try await f.storage.transaction(isolation: .serializable) { txn in
                let estate = try await FactSourceRegrade.estateIdentity(rows: txn.rowStore)
                let clock = EstateClock(generator: HLCGenerator(nodeID: 9))
                return try await FactSourceRegrade.apply(sourceID: f.other.id, priorSource: nil, rows: txn.rowStore,
                    auditLog: txn.auditLog, estateUuid: estate.uuid, actor: "test",
                    merge: { fact, _ in (fact & ~((63 << 6) | (63 << 12))) | (48 << 6) | (32 << 12) },
                    stamp: { try clock.stamp(now: 1_800_000_000_000) })
            }
            Issue.record("expected the gate to refuse the secret public re-grade")
        } catch LocusKitError.invalidContent(let detail) {
            #expect(detail.hasPrefix("fact re-grade rejected for \(Self.otherFact):"), "the refusal names the fact: \(detail)")
        }
        #expect(try await row(f.storage, "kg_facts", Self.otherFact).values == priorRow.values, "the row is unchanged")
        #expect(try await events(f.estate, Self.otherFact).isEmpty, "no event for the fact")
    }

    @Test("a re-grade the gate refuses for an off-scale trust raw writes nothing: trust raw 9 is refused with the re-grade's prefix, the active row is unchanged, and no event is written")
    func regradeOffScaleAccessRawIsRefusedByTheGate() async throws {
        let f = try await fixture()
        let priorRow = try await row(f.storage, "kg_facts", Self.otherFact)
        // Trust raw 9 fits the field but is outside the gate's legal values 0...6.
        // The injected merge reaches the gate without the inbound seam's checks.
        do {
            _ = try await f.storage.transaction(isolation: .serializable) { txn in
                let estate = try await FactSourceRegrade.estateIdentity(rows: txn.rowStore)
                let clock = EstateClock(generator: HLCGenerator(nodeID: 9))
                return try await FactSourceRegrade.apply(sourceID: f.other.id, priorSource: nil, rows: txn.rowStore,
                    auditLog: txn.auditLog, estateUuid: estate.uuid, actor: "test",
                    merge: { fact, _ in (fact & ~(63 << 18)) | (9 << 18) },
                    stamp: { try clock.stamp(now: 1_800_000_000_000) })
            }
            Issue.record("expected the gate to refuse the off-scale trust re-grade")
        } catch LocusKitError.invalidContent(let detail) {
            #expect(detail.hasPrefix("fact re-grade rejected for \(Self.otherFact):"), "the refusal names the fact: \(detail)")
        }
        #expect(try await row(f.storage, "kg_facts", Self.otherFact).values == priorRow.values, "the row is unchanged")
        #expect(try await events(f.estate, Self.otherFact).isEmpty, "no event for the fact")
    }
}
