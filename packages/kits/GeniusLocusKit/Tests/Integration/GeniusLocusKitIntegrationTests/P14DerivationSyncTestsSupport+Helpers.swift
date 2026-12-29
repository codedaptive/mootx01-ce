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

// P14DerivationSyncTests support: the artifact table list and the single-piece helpers (a shipped rank, the
// visible fact IDs, a fact result citing a qualification, a peer's tightened source row).

extension P14DerivationSyncTests {
    static let artifactTables = ["derivation_results", "derivation_result_parts", "kg_facts",
        "fact_derivation_bindings", "kg_fact_canonical_values"]

    /// Rewrites the cloud record of `resultID` to carry `rank` in
    /// `quality_rank`, as an older or hostile sender would ship it.
    func shipRank(_ p: Pair, resultID: String, rank: Int64) async throws {
        let cloud = await p.transport.cloud
        let record = try #require(await cloud.allDataRecords().first { ($0["id"] as? String) == resultID })
        record["quality_rank"] = NSNumber(value: rank)
        await cloud.seed(record: record)
    }

    func visibleFactIDs(_ storage: any Storage) async throws -> [String] {
        try await rows(storage, "kg_facts").compactMap { row in if case let .text(id)? = row["id"] { id } else { nil } }
    }

    /// A typed-free fact result (complete, no artifact) whose reason cites the
    /// transferred qualification `p.result`, staged on B with a result ID that
    /// sorts before (`before: true`) or after the qualification's, and the
    /// receiver policies that accept both.
    func citingFactResult(_ p: Pair, before: Bool) async throws -> (DerivationResult, DerivationReceiverPolicies) {
        let qualification = p.result
        let digest = try qualification.workKey.digest()
        let shape = try #require(qualification.coverage.requestedShapeIDs.first)
        let bytes = "Hello there.".utf8.count
        for createdAt in Int64(0)..<4096 {
            let fact = try DerivationResult(workKey: WorkKey(sourceRevision: qualification.workKey.sourceRevision,
                    taskID: "fact-extraction", semanticRecipeID: "recipe", catalogID: "catalog", targetPolicyRevision: "policy"),
                producerDeviceID: "peer", packageID: "model@1", providerRecipeID: "recipe", qualityProfileID: "profile",
                outcome: .completeEmpty, coverage: DerivationCoverage(requestedShapeIDs: [shape],
                    coveredRangesByShape: [shape: [SourceByteRange(start: 0, end: bytes)]],
                    complete: true, reason: "qualified-exclusions-v1:\(digest)=\(shape)"), artifactRefs: [], createdAt: createdAt)
            guard (fact.resultID < qualification.resultID) == before else { continue }
            try await DerivationStore(storage: p.sb).stage(fact)
            return (fact, DerivationReceiverPolicies(accepted: p.policies.accepted + [acceptancePolicy(fact)]))
        }
        throw P14FailedHook.Failure.interrupted
    }

    /// The producer's source row as a concurrent peer's correction left it:
    /// active again and raised to elevated, stamped after the acceptance, so it
    /// wins the row on the receiver. A local correction of an accepted drawer is
    /// refused by the gate, so this is how a tightening meets accepted facts.
    func tightenedPeerRow(_ p: Pair) async throws -> [StorageRow] {
        try await advanceProducerClock(p)
        var values = try #require(try await rows(p.sa, "drawers").first { $0["id"] == .text(p.source.id) }).values
        let adjective: Int64
        switch values["adjectiveBitmap"] { case .bitmap(let v)?, .int(let v)?: adjective = v; default: adjective = 0 }
        // State bits 0-5 to active (0); sensitivity bits 6-11 to elevated (16).
        values["adjectiveBitmap"] = .bitmap((adjective & ~(63 << 6) & ~63) | (16 << 6))
        return [StorageRow(values: values)]
    }
}
