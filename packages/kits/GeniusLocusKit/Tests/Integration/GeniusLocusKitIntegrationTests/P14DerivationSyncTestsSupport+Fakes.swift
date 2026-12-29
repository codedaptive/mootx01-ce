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

// P14DerivationSyncTests support: the producer fakes (extractor, qualifier, scorer, failing hook) and the
// CloudKitStateActor seam the explicit transport uses.

actor P14CanonicalExtractor: FactExtractor, ShapedFactExtractor {
    nonisolated let spec: FactExtractorModelSpec
    private(set) var calls = 0
    private let rejectedReasons: [String]
    /// The confidence of the one candidate (the operational band follows it).
    private let confidence: Double
    /// Runs once inside the first model call: a change to the source that
    /// lands between inference and publication.
    private var duringInference: (@Sendable () async throws -> Void)?
    init(rejectedReasons: [String] = [], duringInference: (@Sendable () async throws -> Void)? = nil,
         modelID: String = "canonical-test", confidence: Double = 0.99) {
        self.rejectedReasons = rejectedReasons; self.duringInference = duringInference
        self.confidence = confidence
        self.spec = FactExtractorModelSpec(providerID: "p14-fixture", modelID: modelID,
            modelVersion: "1", schemaVersion: "canonical-facts-v1", extractorKind: .specializedModel,
            maximumInputCharacters: 12_000, maximumFactsPerSource: 8)
    }
    nonisolated func shapeCapabilities() -> [FactShapeCapability] {
        [.init(shapeIDs: FactShapeCatalog.shapes.map(\.id), languages: ["en"], textOnly: true,
            maximumInputTokens: 1024, supportedAssertionKinds: [.asserted], templateAdapterID: "p14-test")]
    }
    func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
        calls += 1
        if let change = duringInference { duringInference = nil; try await change() }
        return .init(sourceDigest: request.sourceDigest, providerID: spec.providerID, modelID: spec.modelID,
            modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion,
            candidates: [.init(subject: "Jack", predicate: "birthday_on", object: "June 20",
                evidenceQuote: request.sourceText, confidence: confidence)])
    }
    func extractShaped(_ request: ShapedFactRequest) async throws -> ShapedFactResult {
        let response = try await extract(request.request)
        let candidates = response.candidates.compactMap { candidate -> ShapedFactCandidate? in
            guard case .accepted(let value) = CanonicalFactNormalizer.normalize(.init(candidate: candidate)) else { return nil }
            return .init(candidate: candidate, canonicalValue: value)
        }
        return .init(response: response, canonicalCandidates: candidates,
            coverage: .init(requestedShapeIDs: request.shapeIDs,
                coveredSpansByShape: Dictionary(uniqueKeysWithValues: request.shapeIDs.map {
                    ($0, request.request.eligibleSourceSpans)
                }), complete: true), rejectedReasons: rejectedReasons, outcome: .completeWithResults)
    }
}

actor P14NegativeQualifier: FactQualifier {
    nonisolated let packageID = String(repeating: "a", count: 64)
    nonisolated let providerRecipeID = "p14-classifier-v1"
    nonisolated let taskRecipeID = "fact-qualification-shapes-v1"
    func qualify(_ request: FactQualificationRequest) async throws -> FactQualificationResult {
        .init(inputIdentity: request.inputIdentity, packageID: packageID,
            providerRecipeID: providerRecipeID, catalogID: FactShapeCatalog.catalogID,
            catalogVersion: FactShapeCatalog.version, catalogDigest: FactShapeCatalog.digest,
            scores: request.labels.map { .init(shapeID: $0.id, score: 0.05) },
            coveredSpans: request.source.request.eligibleSourceSpans, truncated: false)
    }
}

struct P14FilingScorer: LatticeScorer {
    let packageID = "p14-classifier-package"
    let providerRecipeID = "filing-recipe-v1"
    let policyProfileID = "qualified-filing-en-v1"
    let supportedLanguages: Set<String> = ["en"]
    let labelLimit = 14
    let inputLimit = 4_096
    func score(request: LatticeScoreRequest) async throws -> LatticeScoreResult {
        LatticeScoreResult.validate(request: request, packageID: packageID,
            providerRecipeID: providerRecipeID, policyProfileID: policyProfileID,
            scores: [.init(code: "600", rawScore: 0.91, scoreKind: .sigmoid),
                .init(code: "500", rawScore: 0.12, scoreKind: .sigmoid)],
            coveredLabelIDs: request.catalog.labels.map(\.labelID), inputTruncated: false)
    }
}

actor P14FailedHook {
    enum Failure: Error { case interrupted }
    private(set) var calls = 0
    func apply(_ batch: AppliedBatch) throws {
        calls += 1
        throw Failure.interrupted
    }
}

/// Test-only seam on `CloudKitStateActor` for P14DerivationSyncTests' explicit transport.
extension CloudKitStateActor {

    /// Detaches the state actor's background outbox drain.
    ///
    /// Every `enable()` builds an `OutboxDrainDebouncer`, arms it when outbox
    /// leftovers exist, and every observed write re-arms it. Its trigger pushes
    /// once writes have been quiet for the coalescing window. This suite drives
    /// transport explicitly, so the trigger must not run. The reference is cleared
    /// before `cancel()` is awaited: `cancel()` suspends, and an observer's
    /// `recordOutbound` running in that gap would otherwise arm the debouncer that
    /// is being cancelled.
    func removeDrainDebouncerForExplicitTransport() async {
        let debouncer = drainDebouncer
        drainDebouncer = nil
        await debouncer?.cancel()
    }

    /// Makes the next outgoing stamp later than the peer and the fixture's explicit instant.
    func advanceClock(after peer: HLC, now: Int64) throws {
        _ = try hlcGenerator.receive(remote: peer, now: max(peer.physicalTime, now) + 1)
    }
}
