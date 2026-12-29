import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    // MARK: Scope, atomicity, arrival and refusals

    // MARK: Accepted facts (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts)

    @Test("a tightening re-grade contests the source's accepted facts and applies the source's access, one demotion event and one re-grade event each; the tightening commits",
          arguments: ["sensitivity", "trust", "exportability"])
    func tighteningDemotesAcceptedFacts(_ axis: String) async throws {
        let f = try await fixture()
        // An accepted fact needs a canonical source (S-1).
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        if axis == "exportability" { try await f.estate.mutate(rowID: f.source.id, kind: .correctExportability(.public_), now: filedAt) }
        let prior = try await addAccepted(f, Self.acceptedID)
        let other = "00000000-0000-4000-8000-00000000f00e"
        _ = try await addAccepted(f, other)
        switch axis {
        case "sensitivity": try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.restricted), now: filedAt)
        case "trust": try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.derived), now: filedAt)
        default: try await f.estate.mutate(rowID: f.source.id, kind: .correctExportability(.private_), now: filedAt)
        }
        let source = try await row(f.storage, "drawers", f.source.id)
        #expect(bits(source, "adjectiveBitmap") & FactSourceRegrade.accessMask != prior & FactSourceRegrade.accessMask,
                "\(axis): the source's tightening committed")
        var stamps: [HLC] = []
        for id in [Self.acceptedID, other] {
            let fact = bits(try await row(f.storage, "kg_facts", id), "adjectiveBitmap")
            #expect(fact & 63 == Int64(RowState.contested.rawValue), "\(axis) \(id): contested")
            #expect(fact & FactSourceRegrade.accessMask == bits(source, "adjectiveBitmap") & FactSourceRegrade.accessMask,
                    "\(axis) \(id): the source's access")
            #expect(fact & ~(FactSourceRegrade.accessMask | 63) == prior & ~(FactSourceRegrade.accessMask | 63))
            let demotion = try await demotionEvents(f.estate, id)
            let regrade = try await regradeEvents(f.estate, id)
            #expect(demotion.count == 1 && regrade.count == 1, "\(axis) \(id): one event of each")
            let contested = (prior & ~63) | Int64(RowState.contested.rawValue)
            #expect(demotion.first?.beforeBitmaps?.adjective == prior)
            #expect(demotion.first?.afterBitmaps.adjective == contested, "the demotion moves only the state")
            #expect(demotion.first?.reason?.contains(f.source.id) == true, "the demotion names the source change")
            #expect(regrade.first?.beforeBitmaps?.adjective == contested)
            #expect(regrade.first?.afterBitmaps.adjective == fact)
            stamps += demotion.map(\.hlc) + regrade.map(\.hlc)
        }
        #expect(Set(stamps.map { "\($0.physicalTime).\($0.logicalCount).\($0.nodeID)" }).count == stamps.count,
                "every event has its own HLC")
        // The rest of the source's facts are re-graded as before; retired rows stay untouched.
        for id in Self.regraded {
            #expect(bits(try await row(f.storage, "kg_facts", id), "adjectiveBitmap") & FactSourceRegrade.accessMask
                    == bits(source, "adjectiveBitmap") & FactSourceRegrade.accessMask)
            #expect(try await demotionEvents(f.estate, id).isEmpty)
        }
        #expect(try await demotionEvents(f.estate, Self.withdrawn).isEmpty)
    }
}
