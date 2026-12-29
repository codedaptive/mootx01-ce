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

// P14DerivationSyncTests: inbound drawer rows carry this device's extraction bits, and an accepted peer
// result settles the source under the same recipe.

extension P14DerivationSyncTests {
    /// Drawer bits 27, 28 and 29 are this device's on inbound sync, recomputed at LocusKit's inbound seam
    /// (`SensitivityFilteredStorage`) under this composition's
    /// `DerivationSyncStorage`: a new row arrives owed whatever the peer
    /// encoded or settled, a refused peer result leaves it owed, the same
    /// content arriving again keeps this device's bits, and changed content is
    /// owed again. Rust twin:
    /// `inbound_drawer_rows_carry_this_devices_extraction_bits`.
    @Test("an inbound drawer row carries this device's span and extraction bits, never the peer's")
    func inboundDrawerRowsCarryThisDevicesExtractionBits() async throws {
        let p = try await pair()
        let extracted = DrawerFeatureFlags.factsExtracted.rawValue
        // Bits 29 (rejected) and 27 (span rows): the other device-local drawer bits.
        let others = DrawerFeatureFlags.factsRejected.rawValue | DrawerFeatureFlags.spanIndexed.rawValue
        func bits(_ values: [String: TypedValue]) -> Int64 {
            switch values["operationalBitmap"] { case .bitmap(let v)?, .int(let v)?: return v; default: return -1 }
        }
        func bitsB() async throws -> Int64 {
            let row = try #require(try await p.sb.rowStore.query(table: "drawers",
                where: .eq(Column(table: "drawers", name: "id"), .text(p.source.id)), orderBy: [], limit: 1, offset: nil).first)
            return bits(row.values)
        }
        let producer = try #require(p.rows["drawers"]?.first { $0["id"] == .text(p.source.id) })
        #expect(bits(producer.values) & extracted != 0, "the producer settled the source")
        for table in ["nodes", "drawers"] { try await send(p, table: table) }
        #expect(try await bitsB() & (extracted | others) == 0, "a new row is owed here, whatever the peer settled")
        let left = try await p.transport.outboxCountB()
        #expect(left == 0, "the recompute never ships back; it left \(left) outbox entries")
        for table in Self.artifactTables { try await send(p, table: table) }
        let refused = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now,
                                                               policies: DerivationReceiverPolicies(accepted: []))
        #expect(refused.refused >= 1 && refused.accepted == 0)
        #expect(try await bitsB() & extracted == 0, "a refused peer result leaves the source owed here")
        // This device settles the source itself; the peer's row then arrives
        // again with the same content and the peer's bits 27, 28 and 29. It also
        // sets bit 26, which passes through, so the row is seen to apply.
        #expect(try await p.b.estate(for: p.bh).setFactsExtracted(drawerId: p.source.id, now: now) == 1)
        // That local write stamped the row's clock; the peer's write must be
        // later than it to win the row, so stamp the producer's clock explicitly.
        try await advanceProducerClock(p)
        let passes: Int64 = 1 << 26
        var peer = producer.values
        peer["operationalBitmap"] = .bitmap(bits(producer.values) | extracted | others | passes)
        try await send(p, table: "drawers", values: [StorageRow(values: peer)])
        #expect(try await bitsB() & passes != 0, "the peer's row applied")
        #expect(try await bitsB() & (extracted | others) == extracted, "same content: this device's bits stay")
        peer["content"] = .text(p.source.content + " Edited.")
        try await send(p, table: "drawers", values: [StorageRow(values: peer)])
        let edited = try #require(try await p.sb.rowStore.query(table: "drawers",
            where: .eq(Column(table: "drawers", name: "id"), .text(p.source.id)), orderBy: [], limit: 1, offset: nil).first)
        #expect(edited["content"] == .text(p.source.content + " Edited."), "the edited row applied")
        #expect(try await bitsB() & (extracted | others) == 0, "changed content is owed here again")
    }

    /// A peer result this device accepts settles the source here, through the
    /// duty, when it is the same configuration: a
    /// complete accepted result under this device's active recipe, at or above
    /// the local publication rank, sets bit 28 without running the extractor.
    /// Another recipe, or an acceptance at a lower rank, leaves the source
    /// owed, and the duty extracts it itself. Rust twin:
    /// `an_accepted_peer_result_settles_the_source_under_the_same_recipe`.
    @Test("an accepted peer result settles the source under the same recipe at or above the local rank")
    func anAcceptedPeerResultSettlesTheSourceUnderTheSameRecipe() async throws {
        for (recipe, rank, settles) in [("p14-canonical-duty", 1, true), ("p14-other-recipe", 1, false),
                                         ("p14-canonical-duty", 0, false)] {
            let p = try await pair()
            try await sendAll(p)
            let ranked = DerivationReceiverPolicies(accepted: [acceptancePolicy(p.result, ranks: [p.result.qualityProfileID: rank])])
            let disposition = try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID,
                policies: ranked, now: now)
            let left = try await p.transport.outboxCountB()
            #expect(left == 0, "the receiver's acceptance ships nothing; it left \(left) outbox entries")
            // A non-accepted disposition is one issue naming the receiver's recorded
            // gate; this row's settles checks would only echo it, so the row ends
            // here and the other rows still run.
            guard disposition == .accepted else {
                let diagnosis = try await acceptanceDiagnosis(p.b, p.bh, storage: p.sb, result: p.result,
                    sourceID: p.source.id, sent: p.rows)
                Issue.record("\(recipe) rank \(rank): \(disposition)\(diagnosis)")
                try await p.a.close(p.ah); try await p.b.close(p.bh)
                continue
            }
            let local = P14CanonicalExtractor()
            _ = try await p.b.activateFactExtractor(local, recipeID: recipe, for: p.bh)
            let report = try await p.b.runFactExtractionBatch(p.bh, limit: 1, now: now.addingTimeInterval(10))
            let drawer = try #require(try await p.b.estate(for: p.bh).getDrawers(ids: [p.source.id]).first)
            if settles {
                #expect(await local.calls == 0, "same recipe: the peer's result settles it, no extraction here")
                #expect(report.skippedSources == 1)
                #expect(drawer.areFactsExtracted, "bit 28 set by the duty")
                #expect(drawer.operationalBitmap & DrawerFeatureFlags.factsRejected.rawValue == 0, "a settlement, not a rejection")
            } else {
                #expect(await local.calls == 1, "\(recipe) rank \(rank): not the same configuration, so this device extracts")
            }
            try await p.a.close(p.ah); try await p.b.close(p.bh)
        }
    }
}
