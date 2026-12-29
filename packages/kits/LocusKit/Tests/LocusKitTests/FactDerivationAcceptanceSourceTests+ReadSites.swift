// FactDerivationAcceptanceSourceTests+ReadSites.swift

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

extension FactDerivationAcceptanceSourceTests {
    // MARK: - 3. Every read site, with neither GLK table present

    @Test("with a source installed every fact read site uses it and reads neither GLK table")
    func seamInstalledReadsNeitherTable() async throws {
        let tripwire = TripwireStorage(base: TestStorage.sqlite(TestStorage.tempURL()))
        let estate = try await boundEstate(tripwire, acceptanceTable: false)
        let source = try await captureSource(estate, content: "R-305 every read site source.")
        let shown = try await bindFact("shown", object: "acme", source: source, estate: estate, storage: tripwire)
        let hidden = try await bindFact("hidden", object: "globex", source: source, estate: estate, storage: tripwire)
        let installed = await estate.installFactDerivationAcceptanceSource(FixedPointerSource(pointers: [
            shown.context.workKeyDigest: shown.matchingPointer,
            hidden.context.workKeyDigest: FactDerivationAcceptancePointer(
                resultID: "r305-result-elsewhere", sourceRevisionDigest: hidden.context.sourceRevisionDigest),
        ]))
        #expect(installed)
        tripwire.log.arm()
        let store = await estate.store

        #expect(try await store.getKGFact(id: shown.fact.id)?.id == shown.fact.id, "getKGFact shown")
        #expect(try await store.getKGFact(id: hidden.fact.id) == nil, "getKGFact hidden")
        let lists: [(String, [KGFact])] = [
            ("kgFacts(forDrawerID:)", try await store.kgFacts(forDrawerID: source.id)),
            ("allKGFacts", try await store.allKGFacts()),
            ("kgFacts(subjectEq:)", try await store.kgFacts(subjectEq: "ann")),
            ("allKGFactsIncludingRetired", try await store.allKGFactsIncludingRetired()),
        ]
        for (site, facts) in lists {
            let ids = Set(facts.map(\.id))
            #expect(ids.contains(shown.fact.id), "\(site) shows the matching fact; got \(ids.sorted())")
            #expect(!ids.contains(hidden.fact.id), "\(site) hides the mismatched fact; got \(ids.sorted())")
        }
        #expect(try await store.countStatusKGFacts() == KGFactStatusCounts(active: 1), "countStatusKGFacts")
        #expect(tripwire.log.reads.isEmpty, "GLK reads with the source installed: \(tripwire.log.reads)")
    }
}
