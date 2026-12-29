// ScoreOrderingTests.swift
//
// Discriminating tests for the Score-Transparent Ordering contract
// (DECISION_SCORE_TRANSPARENT_ORDERING_2026-08-24, ADR status: ACCEPTED).
//
// Six gate tests covering:
//   1a. Pool-exhaustion branch: limit 5 on a 10-item tie group → ALL 10 returned.
//       Fails against a revert that returns exactly 5 arbitrary members.
//   1b. Non-determinate branch: limit 5 on a 25-item tie group that exceeds the
//       4N window → 0 items returned + "tie.nonDeterminate" degraded stage.
//       Fails against a revert that returns exactly 5 arbitrary members.
//    2. Subject ordering: equal-scored items appear in subject-ascending order.
//       Fails against UUID-insertion ordering.
//    3. Cross-estate determinism: two estates with the same (content, subject)
//       pairs return the same result set in the same order for the same query.
//       Fails against any UUID-influenced ordering (the 12/25 class from the study).
//    4. Payload score: every hit carries a non-zero final score.
//       Fails if the score field is dropped or wired to zero.
//    5. Cross-port fixture: reads Tests/Conformance/score_ordering_fixture.json
//       (shared with Rust score_ordering_parity.rs) and verifies the expected
//       subject order against a live recall run.
//
// Gates 1a and 1b live in ScoreOrderingTests+TieResolution.swift; gates 2 to 5
// in ScoreOrderingTests+SubjectOrdering.swift.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitTestSupport
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory

@Suite("Score-Transparent Ordering — discriminating gates (SCORE-ORDERING)", .serialized)
struct ScoreOrderingTests {

    static let writeInstant = Date(timeIntervalSince1970: 1_800_000_000)

    // MARK: - Infrastructure

    /// Open an estate through GeniusLocusKit backed by in-memory storage with
    /// a deterministic embedding model so both BM25 and dense lanes are live
    /// after an impatient capture.
    func provision(ownerSuffix: String) async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-score-ordering-\(ownerSuffix)")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let params = EstateProvisionParams(
            estateName: "Score-Ordering Estate \(ownerSuffix)",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none
        )
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner, params: params,
            embeddingModels: [.deterministic], now: fixedReferenceTime)
        return (kit, handle)
    }

    /// Build a CaptureFrame with the given content and optional subject.
    func frame(content: String, subject: String? = nil) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "score-ordering-tests",
            latticeAnchor: .udc("000"),
            addedBy: "score-ordering-tests",
            embeddingModelID: "test-model-v1",
            subject: subject
        )
    }

    /// Build a unionBest RRF recall request for the given query and limit.
    /// Uses the default filter chain (unconfirmed, sensitivity ≤ elevated) with
    /// full hydration so hit.drawer is populated for subject extraction.
    func recallRequest(query: String, limit: Int) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc),
            mode: .unionBest,
            scoring: .rrf,
            limit: limit,
            fallback: .failClosed,
            queryText: query,
            origin: .internal
        )
    }

    // MARK: - URL helper for cross-port fixture

    /// Resolves Tests/Conformance/score_ordering_fixture.json relative to this
    /// file's location at compile time. The layout is:
    ///   this file → Tests/GeniusLocusKitTests/ScoreOrderingTests.swift
    ///   fixture   → Tests/Conformance/score_ordering_fixture.json
    func scoreOrderingFixtureURL() -> URL {
        let thisFile = URL(fileURLWithPath: #filePath)
        return thisFile
            .deletingLastPathComponent()            // GeniusLocusKitTests/
            .deletingLastPathComponent()            // Tests/
            .appendingPathComponent("Conformance")
            .appendingPathComponent("score_ordering_fixture.json")
    }
}
