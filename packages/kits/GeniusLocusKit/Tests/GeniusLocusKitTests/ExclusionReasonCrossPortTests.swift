import FactExtractionKit
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

/// The exclusion-reason grammar and its proof across ports. Two shared fixtures:
/// `P14-exclusion-reasons.json` (each reason and its parse; Rust twin
/// `exclusion_reason::tests::exclusion_reason_fixture`) and
/// `P14-exclusion-cross-port.json` (each port's envelopes as it writes them;
/// Rust twin `derivation_receiver::exclusion_cross_port_tests`).
///
/// Both ports file a typed fact result under one typed
/// work key revision and compute the whole-source qualification key from the
/// fixture's identity inputs alike, so a receiver configured from the
/// fixture's `receiverConfiguration` accepts the other port's fact result
/// through its policy step and counts its exclusions current against the key
/// it computes itself (`configuredReceiverAcceptsRustFactResult`).
@Suite("Exclusion-reason grammar and cross-port proof")
struct ExclusionReasonCrossPortTests {
    static func fixtureURL(_ name: String) -> URL {
        URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/adr032033/\(name)")
    }

    // MARK: Grammar

    struct ReasonCase: Decodable {
        struct Clause: Decodable { let digest: String; let ranges: [[Int]]?; let shapes: [String] }
        struct Routing: Decodable { let exclusions: [Clause]?; let selections: [String: DerivationCoverage] }
        struct Expected: Decodable { let exclusions: [Clause]?; let routing: Routing? }
        let name: String; let reason: String; let expected: Expected?
    }

    static func clauses(_ written: [ReasonCase.Clause]) -> [ExclusionReason.Clause] {
        written.map { clause in
            ExclusionReason.Clause(digest: clause.digest,
                scope: clause.ranges.map { $0.map { SourceByteRange(start: $0[0], end: $0[1]) } }, shapes: clause.shapes)
        }
    }

    /// This port's typed fact work key for `revision` (`FactDerivationAdapter.typedWorkKey` without a drawer).
    static func typedWorkKey(_ revision: SourceRevision) -> WorkKey {
        WorkKey(sourceRevision: revision, taskID: FactDerivationAdapter.taskID,
                semanticRecipeID: FactDerivationAdapter.typedSemanticRecipeID, catalogID: FactShapeCatalog.catalogID,
                targetPolicyRevision: FactDerivationAdapter.typedTargetPolicyRevision)
    }

    // MARK: This port's own coverage

    static let revision = SourceRevision(estateID: "estate", sourceID: "source", contentDigest: "content",
                                                 contextRevision: "content-kind:0")
    static let base = WorkKey(sourceRevision: revision, taskID: FactQualificationDerivation.taskID,
        semanticRecipeID: FactQualificationDerivation.semanticRecipeID, catalogID: FactShapeCatalog.catalogID,
        targetPolicyRevision: "base-policy")
    static func factResult(_ coverage: DerivationCoverage) throws -> DerivationResult {
        try DerivationResult(workKey: Self.typedWorkKey(revision), producerDeviceID: "local",
            packageID: "extractor@1", providerRecipeID: "extractor-recipe", qualityProfileID: "extractor-profile",
            outcome: .completeEmpty, coverage: coverage, artifactRefs: [], createdAt: 0)
    }

    /// A checkpoint key with no recorded range (written before ranges were
    // MARK: Across ports

    struct CrossPort: Decodable {
        let sourceText: String; let estateId: String; let sourceId: String
        let basePolicyRevision: String; let classifierProfile: String
        let rustProduced: [String]; let swiftProduced: [String]
        struct Qualifier: Decodable, FactQualifier {
            let packageId, providerRecipeId, taskRecipeId: String
            let executionIdentity: String?
            var packageID: String { packageId }
            var providerRecipeID: String { providerRecipeId }
            var taskRecipeID: String { taskRecipeId }
            func qualify(_ request: FactQualificationRequest) async throws -> FactQualificationResult {
                throw CancellationError()
            }
        }
        struct Policy: Decodable {
            let mode: String, profileId: String, qualifiedForFiltering: Bool, languages: [String]
            let positiveThreshold, negativeThreshold: Double
        }
        let qualifier: Qualifier; let policy: Policy; let languageHint: String?
        static func load() throws -> CrossPort {
            try JSONDecoder().decode(CrossPort.self, from: Data(contentsOf: fixtureURL("P14-exclusion-cross-port.json")))
        }
        /// The fixture's `receiverConfiguration`, as a receiver's `qualified-workers.json`.
        static func receiverConfiguration() throws -> DerivationReceiverConfiguration {
            let file = try JSONSerialization.jsonObject(with: Data(contentsOf: fixtureURL("P14-exclusion-cross-port.json")))
            let document = try #require((file as? [String: Any])?["receiverConfiguration"])
            return try DerivationReceiverConfiguration.decode(JSONSerialization.data(withJSONObject: document))
        }
        /// The whole-source qualification key this port computes from the
        /// fixture's identity inputs.
        func computedBase() throws -> WorkKey {
            FactQualificationDerivation.workKey(revision: revision, qualifier: qualifier,
                policy: FactQualificationPolicy(mode: try #require(FactQualificationMode(rawValue: policy.mode)),
                    profileID: policy.profileId, qualifiedForFiltering: policy.qualifiedForFiltering,
                    languages: policy.languages, positiveThreshold: policy.positiveThreshold,
                    negativeThreshold: policy.negativeThreshold),
                languageHint: languageHint)
        }
        var revision: SourceRevision {
            SourceRevision(estateID: estateId, sourceID: sourceId, contentDigest: DerivationIdentity.contentDigest(sourceText),
                           contextRevision: "content-kind:0")
        }
        /// The whole-source classifier work key both sections derive from.
        var base: WorkKey {
            WorkKey(sourceRevision: revision, taskID: FactQualificationDerivation.taskID,
                    semanticRecipeID: FactQualificationDerivation.semanticRecipeID, catalogID: FactShapeCatalog.catalogID,
                    targetPolicyRevision: basePolicyRevision)
        }
        var policies: DerivationReceiverPolicies {
            DerivationReceiverPolicies(accepted: [DerivationAcceptancePolicy(taskID: base.taskID,
                semanticRecipeID: base.semanticRecipeID, catalogID: base.catalogID,
                targetPolicyRevision: base.targetPolicyRevision, qualityRanks: [classifierProfile: 1])])
        }
        static func decoded(_ envelopes: [String]) throws -> [DerivationResult] {
            try envelopes.map { try ReceivedJSON.decode(DerivationResult.self, from: Data($0.utf8)) }
        }
    }

    /// This port's envelopes, built by the shipped writers: the chunk
    /// qualification a positive route files for the shapes it did not route
    /// (`birthday`, `work`) over the source's one chunk (key `scopedWorkKey`,
    /// coverage `scopedReceiptCoverage`, as `publishExclusions` files it) and
    /// the fact result citing it, its scoped clause written by
    /// `TypedFactProgress.coverage` from the recorded range.
    static func swiftProduced(_ f: CrossPort) throws -> [DerivationResult] {
        let n = f.sourceText.utf8.count
        let scope = SourceByteRange(start: 0, end: n)
        let excluded = ["birthday", "work"]
        let negative = try DerivationResult(workKey: FactQualificationDerivation.scopedWorkKey(f.base, shapes: excluded, scope: scope),
            producerDeviceID: "swift-peer", packageID: "classifier-package",
            providerRecipeID: "classifier-recipe", qualityProfileID: f.classifierProfile, outcome: .filteredNegative,
            coverage: try FactQualificationDerivation.scopedReceiptCoverage(shapes: excluded, scope: scope, sourceUTF8ByteCount: n),
            artifactRefs: [], createdAt: 2_000)
        let digest = try negative.workKey.digest()
        let progress = TypedFactProgress(coveredRanges: [scope],
            qualifiedExcludedShapes: [digest: excluded], qualifiedExclusionRanges: [digest: [scope]])
        let fact = try DerivationResult(workKey: Self.typedWorkKey(f.revision), producerDeviceID: "swift-peer",
            packageID: "extractor@1", providerRecipeID: "extractor-recipe", qualityProfileID: "extractor-profile",
            outcome: .completeEmpty, coverage: progress.coverage, artifactRefs: [], createdAt: 2_001)
        return [negative, fact]
    }

    /// An in-memory derivation store with the first `accept` envelopes staged
    /// and accepted under the policy the receiver derives from the base policy.
    static func acceptReceipts(_ f: CrossPort, _ envelopes: [DerivationResult], accept: Int) async throws -> InMemoryStorage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: DerivationStore.schemaDeclaration)
        let store = DerivationStore(storage: storage)
        let snapshot = DerivationSourceSnapshot(revision: f.revision, text: f.sourceText)
        for receipt in envelopes.prefix(accept) {
            try await store.stage(receipt)
            let policy = try #require(f.policies.policy(for: receipt), "a receipt the base policy derives")
            let preparation = try await store.prepare(resultID: receipt.resultID, source: snapshot, policy: policy)
            let prepared = try #require(preparation.prepared, "\(String(describing: preparation.reason))")
            let disposition = try await storage.transaction(isolation: .serializable) { transaction in
                try await DerivationStore.commit(prepared, currentSource: snapshot, rowStore: transaction.rowStore)
            }
            #expect(disposition == .accepted)
        }
        return storage
    }
}
