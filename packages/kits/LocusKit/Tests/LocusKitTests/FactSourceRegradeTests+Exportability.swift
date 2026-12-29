import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("an exportability correction alone re-grades the facts, one event each; making the source public makes its locally filed facts public; accepted and retired facts are untouched; repeating it writes nothing")
    func exportabilityAloneRegrades() async throws {
        let f = try await fixture()
        // An accepted fact needs a canonical source (S-1).
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        let canonical = try await row(f.storage, "drawers", f.source.id)
        let accepted = "00000000-0000-4000-8000-00000000f00b"
        try await f.estate.store.addKGFact(KGFact(id: accepted, subject: "s", predicate: "p", object: "o",
            sourceDrawerID: f.source.id, adjectiveBitmap: (bits(canonical, "adjectiveBitmap") & ~63)
                | Int64(RowState.accepted.rawValue), filedAt: filedAt))
        var before: [String: StorageRow] = [:]
        var priorEvents: [String: Int] = [:]
        for id in Self.regraded + Self.untouched + [accepted] {
            before[id] = try await row(f.storage, "kg_facts", id)
            priorEvents[id] = try await regradeEvents(f.estate, id).count
        }

        // Making the source public relaxes it: every fact here was filed under
        // the source's own access, so no field is floored and each follows it
        // public with one event (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor);
        // the accepted fact stays as it is (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
        // Scope, Accepted facts), and retired facts are not re-graded.
        try await f.estate.mutate(rowID: f.source.id, kind: .correctExportability(.public_), now: filedAt)
        let source = try await row(f.storage, "drawers", f.source.id)
        #expect(FactSourceRegrade.isPublic(bits(source, "adjectiveBitmap")), "the source is public")
        for id in Self.regraded {
            let fact = try await row(f.storage, "kg_facts", id)
            #expect(bits(fact, "adjectiveBitmap") & FactSourceRegrade.accessMask
                    == bits(source, "adjectiveBitmap") & FactSourceRegrade.accessMask, "\(id): public, as its source")
            #expect(try await regradeEvents(f.estate, id).count == priorEvents[id]! + 1, "\(id): one event")
        }
        for id in Self.untouched + [accepted] {
            #expect(try await row(f.storage, "kg_facts", id).values == before[id]!.values, "\(id): unchanged")
            #expect(try await regradeEvents(f.estate, id).count == priorEvents[id]!, "\(id): no event")
        }

        // A fact filed while the source is public, then the source made private
        // again: the exportability-only tightening reaches it with one event.
        let open = "00000000-0000-4000-8000-00000000f011"
        try await file(f, open, adjective: bits(source, "adjectiveBitmap") & ~63)
        let openBefore = try await row(f.storage, "kg_facts", open)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctExportability(.private_), now: filedAt)
        let privateSource = try await row(f.storage, "drawers", f.source.id)
        let fact = try await row(f.storage, "kg_facts", open)
        #expect(bits(fact, "adjectiveBitmap") & FactSourceRegrade.accessMask
                == bits(privateSource, "adjectiveBitmap") & FactSourceRegrade.accessMask, "the access fields follow the source")
        #expect(bits(fact, "adjectiveBitmap") & ~FactSourceRegrade.accessMask
                == bits(openBefore, "adjectiveBitmap") & ~FactSourceRegrade.accessMask, "every other bit kept")
        #expect(bits(fact, "operationalBitmap") & ~KGFact.accessFloorMask == bits(openBefore, "operationalBitmap"),
                "operational bits kept")
        let regrade = try await regradeEvents(f.estate, open)
        #expect(regrade.count == 1, "one audit event")
        #expect(regrade.last?.beforeBitmaps?.adjective == bits(openBefore, "adjectiveBitmap"))
        #expect(regrade.last?.afterBitmaps.adjective == bits(fact, "adjectiveBitmap"))
        for id in Self.regraded {
            #expect(bits(try await row(f.storage, "kg_facts", id), "adjectiveBitmap") == bits(before[id]!, "adjectiveBitmap"),
                    "\(id): private again, as its source")
        }
        for id in Self.untouched + [accepted] {
            #expect(try await row(f.storage, "kg_facts", id).values == before[id]!.values, "\(id): still unchanged")
        }

        // The same correction again writes nothing: no drawer row or event, no fact row or event.
        let drawerEvents = try await events(f.estate, f.source.id).count
        let factEvents = try await events(f.estate, open).count
        try await f.estate.mutate(rowID: f.source.id, kind: .correctExportability(.private_), now: filedAt)
        #expect(try await events(f.estate, f.source.id).count == drawerEvents, "no drawer event")
        #expect(try await row(f.storage, "drawers", f.source.id).values == privateSource.values, "no drawer write")
        #expect(try await events(f.estate, open).count == factEvents, "no fact event")
        #expect(try await row(f.storage, "kg_facts", open).values == fact.values, "no fact write")
    }
}
