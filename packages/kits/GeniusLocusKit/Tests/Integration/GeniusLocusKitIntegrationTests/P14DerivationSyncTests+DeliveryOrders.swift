import CloudKit
import ConvergenceKit
import ConvergenceKitCloudKit
import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit

// P14DerivationSyncTests: every delivery order stays hidden until complete; changed source material and
// corrupt parts refuse late artifacts.

extension P14DerivationSyncTests {
    @Test("all six source/result/part orders remain hidden until all fact families and local acceptance arrive")
    func deliveryOrdersAndNoInference() async throws {
        let f = try P14Fixture.load()
        for order in f.deliveryOrders {
            let p = try await pair()
            let producerCalls = await p.extractor.calls
            #expect(producerCalls == 1)
            try await send(p, table: "nodes")
            // Fact-first is deliberately before its binding: it must not become a legacy fact.
            try await send(p, table: "kg_facts")
            #expect(try await visible(p).isEmpty)
            for table in order {
                try await send(p, table: table)
                #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID,
                    policies: p.policies, now: now) == .waiting)
                #expect(try await visible(p).isEmpty)
            }
            try await send(p, table: "fact_derivation_bindings")
            #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID,
                policies: p.policies, now: now) == .waiting)
            try await send(p, table: "kg_fact_canonical_values")
            #expect(try await visible(p).isEmpty)
            #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID,
                policies: p.policies, now: now) == .accepted)
            let page = try await p.b.queryFacts(.init(catalogID: FactShapeCatalog.catalogID,
                shapeID: "birthday", predicateIDs: [f.predicate], limit: 10), in: p.bh)
            #expect(page.facts.count == 1)
            #expect(page.facts.first?.canonicalValue.normalizedValue == f.normalizedValue)
            #expect(page.facts.first?.fact.evidenceQuote == f.sourceText)
            #expect(try await DerivationStore(storage: p.sb).accepted(workKey: p.result.workKey)?.resultID == p.result.resultID)
            #expect(await p.extractor.calls == producerCalls, "the receiver has no provider registration and never calls the producer")
            let left = try await p.transport.outboxCountB()
            #expect(left == 0, "local acceptance is not an outbound artifact; it left \(left) outbox entries")
            try await p.a.close(p.ah); try await p.b.close(p.bh)
        }
    }

    @Test("changed, deleted, and revoked source material refuses late artifacts")
    func lifecycleBeforeLateArrival() async throws {
        for change in ["rewrite", "delete", "revoke"] {
            let p = try await pair()
            try await send(p, table: "nodes"); try await send(p, table: "drawers")
            var changed = try #require(p.rows["drawers"]?.first { $0["id"] == .text(p.source.id) }).values
            if change == "rewrite" { changed["content"] = .text("Jack's birthday has been corrected.") }
            if change == "delete" { changed["tombstonedAt"] = .timestamp(now.addingTimeInterval(10)) }
            if change == "revoke" {
                let old: Int64
                switch changed["adjectiveBitmap"] { case .bitmap(let n)?, .int(let n)?: old = n; default: old = 0 }
                changed["adjectiveBitmap"] = .bitmap((old & ~(63 << 6)) | (32 << 6))
            }
            try await p.transport.writeLocal(to: p.transport.engineB, storage: p.sb, table: "drawers", row: changed)
            for table in Self.artifactTables { try await send(p, table: table) }
            let result = try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: p.policies, now: now)
            #expect(result == (change == "rewrite" ? .stale : .refused), "\(change): \(result)")
            #expect(try await visible(p).isEmpty)
            #expect(try await DerivationStore(storage: p.sb).accepted(workKey: p.result.workKey) == nil)
        }
    }

    @Test("corrupt artifact bytes are invalid, not an empty or accepted extraction")
    func corruptPart() async throws {
        let p = try await pair()
        for table in ["nodes", "drawers", "derivation_results"] + (try P14Fixture.load()).factFamilies {
            try await send(p, table: table)
        }
        var part = try #require(p.rows["derivation_result_parts"]?.first).values
        part["payload"] = .blob(Data("corrupt".utf8))
        try await send(p, table: "derivation_result_parts", values: [StorageRow(values: part)])
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: p.policies, now: now) == .invalid)
        #expect(try await visible(p).isEmpty)
    }
}
