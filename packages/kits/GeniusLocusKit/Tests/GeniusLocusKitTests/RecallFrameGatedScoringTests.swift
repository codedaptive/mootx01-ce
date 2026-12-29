// RecallFrameGatedScoringTests.swift
//
// Regression tests for RD-01: frame-filtering must gate scoring/tiebreak
// content, not just the final hit set.
//
// Finding 1 (MMR content oracle — BRR Symbols 2+3, Swift Fixes 3+4):
// `recallUnionBest` must only hydrate frame-admissible content into
// `mmrContentByID` and must only admit frame-admissible candidates into
// `unselected`. Test E exercises this code path using `.unionBest` mode
// with `.full` hydration.
//
// Finding 2 (BM25/vector content-sort and slot-stealing oracle — BRR Symbol 6,
// Swift Fix 5): `recallCorpusOnly` must pre-filter BM25/vector lists to
// frame-admissible IDs before the fusion's limit truncation (slot-stealing oracle) and
// must load content only from frame-admissible candidates for the pre-fusion
// content-sort tiebreak (content-sort oracle). Tests A-D exercise this code
// path using `.corpusOnly` mode.
//
// The oracle is verified by provisioning two estates with identical admissible
// drawers but different restricted decoy content, and asserting that both recall
// runs return identical hit content in identical order. Any difference indicates
// a frame-excluded drawer's content leaked into scoring.
//
// Tests A and B live in RecallFrameGatedScoringTests+Exclusion.swift; tests C, D
// and E in RecallFrameGatedScoringTests+OracleInvariance.swift.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitTestSupport
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory

@Suite("Recall frame-gated scoring — RD-01 regression (frame-excluded content must not influence recall)", .serialized)
struct RecallFrameGatedScoringTests {

    static let writeInstant = Date(timeIntervalSince1970: 1_800_000_000)

    // MARK: - Infrastructure

    /// Provision a GLK estate backed by in-memory storage with a deterministic
    /// embedding model so BM25 + dense lanes are live after an impatient capture.
    func provision(ownerSuffix: String) async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-frame-gated-\(ownerSuffix)")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let params = EstateProvisionParams(
            estateName: "Frame-Gated Scoring Estate \(ownerSuffix)",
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

    /// Capture frame for an admissible drawer (default sensitivity = .normal).
    func admissibleFrame(content: String) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "frame-gated-scoring",
            latticeAnchor: .udc("000"),
            addedBy: "rd-01-tests",
            embeddingModelID: "test-model-v1"
        )
    }

    /// Capture frame for a restricted drawer (sensitivity = .restricted).
    /// The default recall frame applies `.sensitivityAtMost(.elevated)`, so
    /// restricted drawers are excluded from all recall results below.
    func restrictedFrame(content: String) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "frame-gated-scoring",
            latticeAnchor: .udc("001"),
            addedBy: "rd-01-tests",
            embeddingModelID: "test-model-v1",
            sensitivity: .restricted
        )
    }

    /// Recall request using the DEFAULT frame (BitmapEvaluator default insertion
    /// adds `.sensitivityAtMost(.elevated)` so restricted/secret drawers are
    /// excluded) with `.corpusOnly` mode. `.full` hydration exercises the
    /// content-sort path (Fix 5 / BRR Symbol 6): frame-excluded content must not
    /// enter `corpusContentByID` or influence BM25/vector pre-fusion ranks.
    func recallRequest(query: String, limit: Int = 20) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .full,
                ordering: .byEventTimeDesc),
            mode: .corpusOnly,
            scoring: .rrf,
            limit: limit,
            fallback: .failClosed,
            queryText: query,
            origin: .internal
        )
    }
}
