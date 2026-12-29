// DerivationQualityRankTests+Coverage.swift
//
// DerivationQualityRankTests: a survivor behind many attempt records, and partial
// coverage after an out-selected discard (suite declared in DerivationQualityRankTests.swift).

import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@_spi(Testing) @testable import GeniusLocusKit
import SubstrateTypes

extension DerivationQualityRankTests {

    @Test("a source with more than 64 attempt records still finds its older unranked publication")
    func survivorBehindManyAttemptRecordsIsRestored() async throws {
        let f = try await fixture("rank-attempts")
        let best = try await staged(f, "best", at: 1)
        // A publication whose ID sorts in the upper half, so 65 attempt
        // records below it come quickly.
        var strongOffset: Int64 = 2
        var strong = try publication(f, "strong", at: strongOffset)
        while strong.resultID < "8" { strongOffset += 1; strong = try publication(f, "strong", at: strongOffset) }
        try await DerivationStore(storage: f.storage).stage(strong)
        _ = try await f.kit.reconcileDerivedArtifacts(f.handle, now: now, policies: f.policies)
        _ = try await f.storage.rowStore.update(table: "derivation_results", values: ["quality_rank": .null],
            where: .eq(Column(table: "derivation_results", name: "id"), .text(strong.resultID)))
        // Attempt records (no artifact, coverage not complete) until 65 of
        // them sort before the publication in result-ID order.
        let store = DerivationStore(storage: f.storage)
        var before = 0, offset: Int64 = 1_000_000
        while before < 65 {
            let attempt = try DerivationResult(workKey: f.work, producerDeviceID: "local", packageID: "model@1",
                providerRecipeID: "recipe", qualityProfileID: "weak", outcome: .partial,
                coverage: DerivationCoverage(requestedShapeIDs: [FactDerivationAdapter.shapeID], coveredRangesByShape: [:],
                    omittedRanges: [SourceByteRange(start: 0, end: f.sourceLength)], complete: false, reason: "attempt"),
                artifactRefs: [], createdAt: EpochMillis.from(now) + offset)
            try await store.stage(attempt)
            if attempt.resultID < strong.resultID { before += 1 }
            offset += 1
        }
        try await deleteBySync(f, best)
        let report = try await f.kit.reconcileDerivedArtifacts(f.handle, now: now.addingTimeInterval(100), policies: f.policies)
        #expect(report.restored == 1)
        #expect(try await store.accepted(workKey: f.work)?.resultID == strong.resultID)
        try await f.kit.close(f.handle)
    }

    @Test("a source whose out-selected result was discarded still reports partial coverage")
    func outSelectedAndDiscardedKeepsPartialCoverage() async throws {
        let f = try await fixture("coverage-out-selected")
        let work = FactDerivationAdapter.typedWorkKey(estateID: f.handle.estateUUID.uuidString.lowercased(), source: f.source)
        let shapes = FactShapeCatalog.shapes.map(\.id)
        let store = DerivationStore(storage: f.storage)
        let policy = DerivationAcceptancePolicy(taskID: work.taskID, semanticRecipeID: work.semanticRecipeID,
            catalogID: work.catalogID, targetPolicyRevision: work.targetPolicyRevision, qualityRanks: ["strong": 5, "weak": 2])
        let snapshot = DerivationSourceSnapshot(revision: work.sourceRevision, text: f.source.content)
        // A partial publication carries its canonical-facts artifact (an empty
        // fact list is enough: the two ranks differ, so no payload is compared).
        let payload = Data(#"{"facts":[]}"#.utf8)
        let artifact = DerivationArtifactRef(artifactID: "canonical-facts-v1", kind: "kg-canonical-facts.v1",
            digest: DerivationIdentity.rawDigest(payload), byteCount: payload.count)
        func publish(_ profile: String, at offset: Int64) async throws -> (DerivationResult, DerivationDisposition) {
            let result = try DerivationResult(workKey: work, producerDeviceID: "local", packageID: "model@1",
                providerRecipeID: "recipe", qualityProfileID: profile, outcome: .partial,
                coverage: DerivationCoverage(requestedShapeIDs: shapes, coveredRangesByShape: [shapes[0]: [SourceByteRange(start: 0, end: 5)]],
                    omittedRanges: [SourceByteRange(start: 5, end: f.sourceLength)], complete: false),
                artifactRefs: [artifact], createdAt: EpochMillis.from(now) + offset)
            try await store.stage(result)
            try await store.stagePart(DerivationResultPart(resultID: result.resultID, artifactID: "canonical-facts-v1",
                partIndex: 0, bytes: payload))
            let prepared = try #require(try await store.prepare(resultID: result.resultID, source: snapshot, policy: policy,
                validateArtifacts: { _, _, _ in true }).prepared)
            return (result, try await DerivationStore.commit(prepared, currentSource: snapshot, rowStore: f.storage.rowStore))
        }
        #expect(try await publish("strong", at: 1).1 == .accepted)
        let (weak, disposition) = try await publish("weak", at: 2)
        #expect(disposition == .retained, "the weaker publication loses the selection")
        #expect(try await store.discardUnaccepted(resultID: weak.resultID), "the out-selected result is discarded")
        let coverage = try await f.kit.factQueryCoverage(FactQuery(catalogID: FactShapeCatalog.catalogID,
            predicateIDs: ["works_at"], limit: 10), in: f.handle)
        #expect(coverage.partial == 1 && coverage.deferred == 0 && coverage.legacyUnknown == 0 && !coverage.complete)
        try await f.kit.close(f.handle)
    }
}
