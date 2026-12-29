import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("tightening the source above the floor tightens the fact; relaxing it back lowers the fact only to its floor; the re-grade event records the floor")
    func tighteningAboveTheFloorAndRelaxingBack() async throws {
        let f = try await fixture()
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        let filed = with(source & ~63, sensitivity: 16)
        try await file(f, Self.secretID, adjective: filed, operational: reviewBits)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.secret), now: filedAt)
        var fact = try await row(f.storage, "kg_facts", Self.secretID)
        #expect((bits(fact, "adjectiveBitmap") >> 6) & 63 == 48, "tightened to secret")
        #expect(bits(fact, "operationalBitmap") & ~KGFact.accessFloorMask == reviewBits, "other operational bits kept")
        let first = try #require(try await regradeEvents(f.estate, Self.secretID).first)
        #expect(first.beforeBitmaps?.operational == reviewBits)
        #expect(first.afterBitmaps.operational == bits(fact, "operationalBitmap"), "the event records the floor it wrote")
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.normal), now: filedAt)
        fact = try await row(f.storage, "kg_facts", Self.secretID)
        #expect(bits(fact, "adjectiveBitmap") == filed, "lowered only to its floor (elevated)")
        // A fact filed under the source's own access goes all the way back.
        #expect(bits(try await row(f.storage, "kg_facts", Self.active), "adjectiveBitmap") & FactSourceRegrade.accessMask
                == source & FactSourceRegrade.accessMask)
    }

    @Test("a demoted fact never ends looser than its accepted access: accepted, a tightening demotes it, a relaxation, then an unrelated tightening",
          arguments: ["local", "peer"])
    func aDemotedFactKeepsItsAcceptedAccess(_ path: String) async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        let accepted = try await addAccepted(f, Self.acceptedID)
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        func neverLooser(_ step: String) async throws {
            let fact = bits(try await row(f.storage, "kg_facts", Self.acceptedID), "adjectiveBitmap")
            #expect(FactSourceRegrade.sensitivityRank(fact) >= FactSourceRegrade.sensitivityRank(accepted), "\(path) \(step): sensitivity")
            #expect(!FactSourceRegrade.isPublic(fact), "\(path) \(step): private, as it was accepted")
            #expect((fact >> 18) & 63 >= (accepted >> 18) & 63, "\(path) \(step): trust")
        }
        // A tightening demotes it.
        try await regradeSource(f, path, to: with(source, sensitivity: 16))
        #expect(bits(try await row(f.storage, "kg_facts", Self.acceptedID), "adjectiveBitmap") & 63
                == Int64(RowState.contested.rawValue))
        let operational = bits(try await row(f.storage, "kg_facts", Self.acceptedID), "operationalBitmap")
        #expect(KGFact.accessFloor(operational: operational) == accepted & FactSourceRegrade.accessMask,
                "\(path): the floor is the access it held while accepted, on every field")
        try await neverLooser("demoted")
        // A relaxation: the source back to normal and made public.
        try await regradeSource(f, path, to: with(source, exportability: 32))
        try await neverLooser("relaxed")
        #expect(bits(try await row(f.storage, "kg_facts", Self.acceptedID), "adjectiveBitmap") & FactSourceRegrade.accessMask
                == accepted & FactSourceRegrade.accessMask, "\(path): back to its accepted access")
        // An unrelated tightening.
        try await regradeSource(f, path, to: with(source, exportability: 32, trust: 4))
        try await neverLooser("tightened again")
        #expect((bits(try await row(f.storage, "kg_facts", Self.acceptedID), "adjectiveBitmap") >> 18) & 63 == 4)
    }

    @Test("a re-grade counts the facts whose floor stopped a relaxation, the count the re-grade logs beside the demotions")
    func aRegradeCountsTheFactsItsFloorHeldUp() async throws {
        let f = try await fixture()
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        try await file(f, Self.secretID, adjective: with(source & ~63, sensitivity: 48))
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.restricted), now: filedAt)
        let tightened = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        // The relaxation back to normal, applied as the drawer write applies it.
        let outcome = try await f.storage.transaction(isolation: .serializable) { txn in
            _ = try await txn.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(source)],
                where: .eq(Column(table: "drawers", name: "id"), .text(f.source.id)))
            let estate = try await FactSourceRegrade.estateIdentity(rows: txn.rowStore)
            let clock = EstateClock(generator: HLCGenerator(nodeID: 9))
            return try await FactSourceRegrade.apply(sourceID: f.source.id, priorSource: tightened, rows: txn.rowStore,
                auditLog: txn.auditLog, estateUuid: estate.uuid, actor: "test",
                stamp: { try clock.stamp(now: 1_800_000_000_000) })
        }
        #expect(outcome == FactSourceRegrade.Outcome(regraded: Self.regraded.count, demoted: 0, heldUp: 1),
                "the secret fact is held at its floor, the facts filed under the source relax")
        #expect((bits(try await row(f.storage, "kg_facts", Self.secretID), "adjectiveBitmap") >> 6) & 63 == 48)
        // The line the store and the seam log (`Outcome.summary`).
        #expect(outcome.summary == "\(Self.regraded.count) fact(s) re-graded, 0 accepted fact(s) contested, 1 fact(s) held at their filed-access floor")
        #expect(FactSourceRegrade.Outcome(regraded: 3).summary == nil, "nothing demoted or held up is not logged")
        #expect(FactSourceRegrade.Outcome(demoted: 1).summary != nil)
        #expect(FactSourceRegrade.floorHeld(prior: with(0, exportability: 0), merged: with(0, exportability: 32),
                                            floored: with(0, exportability: 0)))
        #expect(!FactSourceRegrade.floorHeld(prior: with(0, sensitivity: 16), merged: with(0, sensitivity: 32),
                                             floored: with(0, sensitivity: 48)), "a tightening is never held up")
    }
}
