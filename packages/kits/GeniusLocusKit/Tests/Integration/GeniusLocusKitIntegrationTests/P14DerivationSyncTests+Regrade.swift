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

// P14DerivationSyncTests: producer and receiver re-grades and tightenings, before and after acceptance.

extension P14DerivationSyncTests {
    @Test("a source re-graded on the producer after acceptance reaches the receiver's facts through the engine, with the receiver's own events")
    func regradeAfterAcceptanceReachesTheReceiver() async throws {
        let p = try await pair()
        try await sendAll(p)
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID,
            policies: p.policies, now: now) == .accepted)
        let ids = try await visible(p).map(\.id)
        #expect(!ids.isEmpty)
        // The receiver's apply stamped the drawer's clock; the producer's
        // re-grade must be later to win the row.
        try await advanceProducerClock(p)
        try await p.a.mutate(p.ah, MutateFrame(rowID: p.source.id, kind: .correctSensitivity(.elevated)), now: now)
        try await send(p, table: "drawers", values: try await rows(p.sa, "drawers").filter { $0["id"] == .text(p.source.id) })
        let source = try #require(try await p.b.estate(for: p.bh).getDrawers(ids: [p.source.id]).first)
        #expect(source.adjectiveSensitivity == .elevated, "the re-grade applied")
        // Access fields: adjective bits 6-23.
        let access: Int64 = (1 << 24) - (1 << 6)
        let facts = try await p.b.estate(for: p.bh).allKGFacts()
        for id in ids {
            let fact = try #require(facts.first { $0.id == id })
            #expect(fact.adjectiveBitmap & access == source.adjectiveBitmap & access, "\(id): the receiver's copy follows")
            let events = try await p.sb.auditLog.eventsForRow(RowKeyDerivation.deterministicRowKey(from: id))
                .filter { $0.verb == "regradeFromSource" }
            #expect(events.count == 1 && events.first?.actor == "inbound-sync", "\(id): one receiver event")
        }
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }

    @Test("facts filed accepted with their source and contested on the receiver by a peer's tightening before acceptance: the result is still accepted")
    func demotedBeforeAcceptanceStillAccepts() async throws {
        let p = try await pair(acceptedSource: true)
        try await sendAll(p)
        // Before acceptance the receiver's copies are stored but not yet
        // visible, so they are read from the row store. Adjective bits 0-5 are
        // the state, 6-11 the sensitivity.
        func stored() async throws -> [(id: String, adjective: Int64)] {
            try await rows(p.sb, "kg_facts").filter { $0["sourceDrawerID"] == .text(p.source.id) }.map { row in
                guard case .text(let id)? = row["id"] else { return ("", 0) }
                switch row["adjectiveBitmap"] { case .bitmap(let v)?, .int(let v)?: return (id, v); default: return (id, 0) }
            }
        }
        let filed = try await stored()
        #expect(!filed.isEmpty)
        for fact in filed { #expect(fact.adjective & 63 == 3, "\(fact.id): filed with its accepted source's state") }
        try await send(p, table: "drawers", values: try await tightenedPeerRow(p))
        let tightened = try await stored()
        #expect(!tightened.isEmpty, "the receiver still holds the source's facts after the tightening")
        for fact in tightened {
            #expect(fact.adjective & 63 == 2, "\(fact.id): contested by the tightening")
            #expect(fact.adjective >> 6 & 63 == 16, "\(fact.id): elevated")
            let events = try await p.sb.auditLog.eventsForRow(RowKeyDerivation.deterministicRowKey(from: fact.id))
            #expect(events.filter { $0.verb == "contestFromSourceRegrade" && $0.actor == "inbound-sync" }.count == 1)
            #expect(events.filter { $0.verb == "regradeFromSource" && $0.actor == "inbound-sync" }.count == 1)
        }
        let disposition = try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID,
            policies: p.policies, now: now)
        // On a non-accepted disposition: the receiver's recorded gate and reason,
        // a missing source row, and how many of the result's rows B holds.
        let diagnosis = disposition == .accepted ? "" : try await acceptanceDiagnosis(p.b, p.bh, storage: p.sb,
            result: p.result, sourceID: p.source.id, sent: p.rows)
        #expect(disposition == .accepted, "a contested copy of an accepted artifact fact agrees: \(disposition)\(diagnosis)")
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }

    @Test("a fact contested on the receiver after its result was accepted: the cursor's next lap retains the result")
    func demotedAfterAcceptanceIsRetained() async throws {
        let p = try await pair(acceptedSource: true)
        try await sendAll(p)
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID,
            policies: p.policies, now: now) == .accepted)
        try await send(p, table: "drawers", values: try await tightenedPeerRow(p))
        let facts = try await visible(p)
        #expect(!facts.isEmpty)
        for fact in facts { #expect(fact.state == .contested, "\(fact.id)") }
        let report = try await p.b.reconcileDerivedArtifacts(p.bh, now: now, policies: p.policies)
        #expect(report.retained >= 1, "the accepted result is retained")
        #expect(report.refused == 0 && report.stale == 0 && report.invalid == 0)
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }

    @Test("a trust re-grade on the receiver before the result arrives: the facts arrive under the held trust and the result is still accepted",
          arguments: [false, true])
    func receiverRegradeBeforeArrivalStillAccepts(storedLowercase: Bool) async throws {
        let p = try await pair()
        for table in ["nodes", "drawers"] { try await send(p, table: table) }
        try await p.b.mutate(p.bh, MutateFrame(rowID: p.source.id, kind: .correctTrust(.derived)), now: now)
        for table in Self.artifactTables { try await send(p, table: table) }
        // The held trust agrees only through the source the artifact's facts name.
        if storedLowercase { try await storeSourceLowercase(p) }
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID,
            policies: p.policies, now: now) == .accepted, "the access fields agree with the held source")
        let facts = try await visible(p)
        #expect(!facts.isEmpty)
        for fact in facts { #expect(fact.trust == .derived, "\(fact.id): the held trust") }
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }
}
