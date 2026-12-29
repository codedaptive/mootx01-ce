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

// P14DerivationSyncTests: transferred classifier and qualification-negative envelopes, and the v1
// qualification proof.

extension P14DerivationSyncTests {
    @Test("transferred classifier suggestion is reviewable without a scorer and cannot silently change filing")
    func classifierEnvelope() async throws {
        let f = try P14Fixture.load(); let p = try await pair(classifier: true)
        for table in ["derivation_result_parts", "derivation_results", "nodes", "drawers"] { try await send(p, table: table) }
        #expect(try await p.b.reviewLatticeScores(p.bh, sourceIDs: [p.source.id], catalog: p.catalog,
            policy: p.latticePolicy).isEmpty)
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: p.policies, now: now) == .accepted)
        let suggestions = try await p.b.reviewLatticeScores(p.bh, sourceIDs: [p.source.id], catalog: p.catalog, policy: p.latticePolicy)
        #expect(suggestions.count == 1 && suggestions.first?.suggestedCode == f.suggestedCode)
        let estate = try await p.b.estate(for: p.bh)
        #expect(try await estate.getDrawers(ids: [p.source.id]).first?.udcCode == f.currentCode)
        let residueB = try await OutboxStore.readBatch(from: p.sb, limit: Int.max)
            .map { "\($0.tableName)/\($0.event.rawValue)/\($0.rowKey)" }
        #expect(residueB.isEmpty, "B's outbox held [\(residueB.joined(separator: ", "))]")
        #expect(await p.extractor.calls == 0)
    }

    @Test("qualification-negative transfer settles its own work without inventing facts or extraction success",
          arguments: [false, true])
    func qualifierNegativeEnvelope(storedLowercase: Bool) async throws {
        let p = try await pair(qualifiedNegative: true)
        #expect(p.result.outcome == .filteredNegative && p.result.artifactRefs.isEmpty)
        #expect(await p.extractor.calls == 0)
        for table in ["derivation_results", "nodes", "drawers"] { try await send(p, table: table) }
        if storedLowercase { try await storeSourceLowercase(p) }
        // Acceptance's only write to a synced table on this path is the quality_rank
        // update on derivation_results, a sync-excluded column, so B's boundary yields
        // nothing for it; its other write, the acceptance pointer, is to
        // derivation_acceptance, which does not sync. The marker row's delete, written
        // after acceptance, passes through the boundary as a body-free delete; it is the
        // first change only if the rank update yielded neither an update nor a retraction.
        let boundaryB = try #require(await p.transport.storageB as? DerivationSyncStorage)
        let changes = await boundaryB.observer.observe(table: "derivation_results", events: [.update, .delete])
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: p.policies, now: now) == .accepted)
        let resultRow = try #require(try await rows(p.sb, "derivation_results").first { $0["id"] == .text(p.result.resultID) })
        #expect(try await boundaryB.permitsOutbound(table: "derivation_results", values: resultRow.values),
                "B's boundary permits the accepted result's source")
        // Sync-tagged writes carry origin .syncApply, so B's engine records no outbox entry for them.
        let marker = UUID()
        var markerValues = resultRow.values
        markerValues["id"] = .text(marker.uuidString)
        markerValues["work_key_digest"] = .text(marker.uuidString)
        _ = try await p.sb.rowStore.insertSync(table: "derivation_results", values: markerValues)
        _ = try await p.sb.rowStore.deleteSync(table: "derivation_results",
            where: .eq(Column(table: "derivation_results", name: "id"), .text(marker.uuidString)))
        let first = try #require(await firstChange(changes,
            awaiting: "B's boundary delete of the marker row"),
            "B's boundary stream ended without the marker row's delete")
        #expect(first.rowKey == marker && first.event == .delete,
                "the rank-only update yields no change before the marker's delete: \(first.event) \(String(describing: first.rowKey))")
        let accepted = try await DerivationStore(storage: p.sb).accepted(workKey: p.result.workKey)
        #expect(accepted?.outcome == .filteredNegative)
        #expect(try await rows(p.sb, "kg_facts").isEmpty)
        #expect(try await rows(p.sb, "derivation_result_parts").isEmpty)
        let estate = try await p.b.estate(for: p.bh)
        #expect(try await estate.getDrawers(ids: [p.source.id]).first?.areFactsExtracted == false)
        // Read once, with no wait: no later entry can appear. Acceptance's update of
        // derivation_results changes only quality_rank, an excluded column, so B's
        // boundary drops it and the engine's recorder would kill it too
        // (CloudKitStateActor+RecordOutbound.swift, the changedColumns storm kill);
        // derivation_acceptance is not a synced table; the marker writes are .syncApply.
        // On failure, names each entry B holds.
        let residueB = try await OutboxStore.readBatch(from: p.sb, limit: Int.max)
            .map { "\($0.tableName)/\($0.event.rawValue)/\($0.rowKey)" }
        #expect(residueB.isEmpty, "B's outbox held [\(residueB.joined(separator: ", "))]")
    }

    /// A fact result's `qualified-exclusions-v1:` proof against the
    /// qualification it cites: Rust's v1 rules. A valid exclusion is accepted. An excluded shape
    /// the qualification never requested is refused. A
    /// proof checked against another source size is refused, because the
    /// qualification must cover each excluded shape over the whole source.
    @Test("the v1 qualification proof checks the cited qualification's requested and covered shapes")
    func qualificationProofChecksTheCitedQualification() async throws {
        let p = try await pair(qualifiedNegative: true)
        for table in ["derivation_results", "nodes", "drawers"] { try await send(p, table: table) }
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: p.policies, now: now) == .accepted)
        let qualification = p.result
        let digest = try qualification.workKey.digest()
        let shape = try #require(qualification.coverage.requestedShapeIDs.first)
        #expect(!qualification.coverage.requestedShapeIDs.contains("p14-unexamined"))
        let bytes = "Hello there.".utf8.count
        func proof(_ excluded: String, requested: [String]) throws -> DerivationResult {
            try DerivationResult(workKey: WorkKey(sourceRevision: qualification.workKey.sourceRevision,
                    taskID: "fact-extraction", semanticRecipeID: "recipe", catalogID: "catalog", targetPolicyRevision: "policy"),
                producerDeviceID: "peer", packageID: "model@1", providerRecipeID: "recipe", qualityProfileID: "profile",
                outcome: .completeEmpty, coverage: DerivationCoverage(requestedShapeIDs: requested, coveredRangesByShape: [:],
                    complete: true, reason: "qualified-exclusions-v1:\(digest)=\(excluded)"), artifactRefs: [], createdAt: 0)
        }
        func check(_ result: DerivationResult, bytes: Int) async throws -> QualificationProofCheck {
            try await GeniusLocusKit.validateQualificationProof(result, rows: p.sb.rowStore, policies: p.policies, sourceUTF8ByteCount: bytes)
        }
        #expect(try await check(try proof(shape, requested: [shape]), bytes: bytes) == .valid)
        #expect(try await check(try proof("p14-unexamined", requested: [shape, "p14-unexamined"]), bytes: bytes) == .refused)
        #expect(try await check(try proof(shape, requested: [shape]), bytes: bytes + 1) == .refused)
    }
}
