import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

/// The receive entry point's rules, read from the shared fixture
/// `Tests/Fixtures/adr032033/P14-duplicate-key-artifacts.json`: a key named
/// twice in any object, a non-ASCII key at a declared
/// dictionary position, and text `JSONDecoder` reads but serde_json refuses (a
/// leading byte-order mark, a comma before `}` or `]`); a key
/// holding a confusable scalar, a fraction or exponent in an integer field, a
/// bad escape in a value the type does not name, and a non-ASCII identifier;
/// a wrong JSON kind, null included, at a text or number
/// field. Every refused case fails the entry point (`ReceivedJSON`)
/// and the receiver's read of its document (`receivedFacts`, or the envelope
/// decode); every accepted case (the duplicate removed, keys equal only under
/// normalization in a fact object, ASCII keys at each dictionary position, a
/// 19-digit bitmap, non-ASCII text outside identifiers) decodes.
/// An envelope with a duplicated key is refused at `DerivationStore.result`,
/// and the receiver's artifact check refuses every refused `facts-v1` case.
/// Rust twin: `derivation_receiver::duplicate_key_tests`.
@Suite("Received duplicate keys, cross-port", .serialized)
struct ReceivedDuplicateKeyCrossPortTests {
    struct Fixture: Decodable {
        struct Case: Decodable { let name: String; let artifactID: String; let rule: String; let text: String }
        let refused: [Case]
        let accepted: [Case]
        let baseArtifact: String

        static func load() throws -> Self {
            let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
                .appendingPathComponent("Fixtures/adr032033/P14-duplicate-key-artifacts.json")
            return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
        }
    }

    /// The fixture's document for a case: an artifact ID, or `envelope`.
    static func document(_ artifactID: String) -> ReceivedJSON.Document {
        switch artifactID {
        case "envelope": .envelope
        case "canonical-facts-v1": .canonicalFacts
        default: .facts
        }
    }

    /// The receiver's read of a case's document: `receivedFacts` for an
    /// artifact, the entry point's envelope decode for an envelope.
    static func receive(_ c: Fixture.Case) throws -> Int {
        let bytes = Data(c.text.utf8)
        if c.artifactID == "envelope" {
            return try ReceivedJSON.decode(DerivationResult.self, from: bytes).coverage.coveredRangesByShape.count
        }
        let facts = try GeniusLocusKit.receivedFacts([c.artifactID: bytes]).facts
        #expect(facts.first?.subject == "Ada", "\(c.name)")
        return facts.count
    }

    /// The pre-fix read: the bare `JSONDecoder` decode of the case's document,
    /// which accepts every refused case.
    static func bareDecode(_ c: Fixture.Case) throws {
        let bytes = Data(c.text.utf8)
        switch document(c.artifactID) {
        case .envelope: _ = try JSONDecoder().decode(DerivationResult.self, from: bytes)
        case .canonicalFacts: _ = try JSONDecoder().decode(ReceivedCanonicalFacts.self, from: bytes)
        case .facts, .latticeScore: _ = try JSONDecoder().decode([KGFact].self, from: bytes)
        // `document(_:)` names artifacts and envelopes only; the reason bodies
        // have their own cases (`ExclusionReasonCrossPortTests`).
        case .routingSelections, .templateSelection: Issue.record("\(c.name) names no reason body")
        }
    }

    /// The refused cases Swift's own decoder refuses too (the split was Rust's:
    /// its `Value` fact read took them as no integer, "" or 0).
    static let refusedByJSONDecoder: Set<String> = ["factIntegerAboveInt64", "factIntegerBelowInt64", "factIntegerLeadingZero",
        "factSubjectNumber", "factPredicateNull", "factObjectBoolean", "factSearchProjectionArray", "factFiledAtString",
        "factFiledAtNull", "canonicalNormalizedValueNumber", "canonicalConfidenceString", "envelopeReasonNumber"]

    /// CPU time this thread has used so far. Waiting for a core is not counted,
    /// so a bound on the difference holds under any machine load.
    static func threadCPUTime() -> Duration {
        .nanoseconds(Int64(clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID)))
    }

    /// The 2S21c fixture fact's result: `facts-v1`, package `model@1`.
    static func result(text: String, artifact: Data?) throws -> DerivationResult {
        let revision = SourceRevision(estateID: "estate", sourceID: "2s21c-source",
            contentDigest: DerivationIdentity.contentDigest(text), contextRevision: "content-kind:0")
        return try DerivationResult(workKey: WorkKey(sourceRevision: revision, taskID: FactDerivationAdapter.taskID,
                semanticRecipeID: FactDerivationAdapter.semanticRecipeID, catalogID: FactDerivationAdapter.catalogID,
                targetPolicyRevision: FactDerivationAdapter.targetPolicyRevision),
            producerDeviceID: "peer", packageID: "model@1", providerRecipeID: "recipe", qualityProfileID: "profile",
            outcome: artifact == nil ? .completeEmpty : .completeWithResults,
            coverage: DerivationCoverage(requestedShapeIDs: [FactDerivationAdapter.shapeID],
                coveredRangesByShape: [FactDerivationAdapter.shapeID: [.init(start: 0, end: text.utf8.count)]],
                complete: true),
            artifactRefs: artifact.map { [DerivationArtifactRef(artifactID: "facts-v1", kind: "kg-facts.v1",
                digest: DerivationIdentity.rawDigest($0), byteCount: $0.count)] } ?? [],
            createdAt: 0)
    }
}
