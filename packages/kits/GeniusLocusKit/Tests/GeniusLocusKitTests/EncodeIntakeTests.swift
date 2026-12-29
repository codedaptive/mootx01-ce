// EncodeIntakeTests.swift
//
// Dual-Path Intake acceptance line (P3/P4/P6): proves the previously-dark
// semantic-recall lane is now LIT for normally-captured content.
//
// Before this wiring, a capture wrote a LocusKit drawer row only — never
// chunked, never BM25-indexed — so a `moot_memory_search`-style hybrid recall
// could only find captured content via the Locus structured lane, never the
// BM25/vector semantic lane. These tests provision an estate (which mounts the
// dedicated encode queue, D-B), capture through the mode-aware write verb, and
// assert the drawer comes back via the CORPUS BM25 lane (`.corpusBM25`) — the
// lane that was dark before. Two paths:
//
//   • REGULAR: capture returns, awaitEncodeDrain() blocks until the encode
//     worker has ingested, then recall returns the drawer via .corpusBM25.
//   • IMPATIENT: capture ingests inline, so recall returns the drawer via
//     .corpusBM25 immediately, with NO drain wait.
//
// GATED BEHIND GLK_LATENCY_TESTS=1 (skipped by default): the drain barriers
// here ride the default 30 s awaitEncodeDrain cap over CPU-bound embed work.
// Under a bare `swift test`, the package's 117 suites run in parallel and
// saturate every core — a single claimed chunk can sit mid-embed past the cap
// and the suite false-fails with `.drainTimeout(pending: 0, inFlight: 1)`
// while passing in seconds alone. `make test` runs this suite in a dedicated
// isolated pass (GLK_LATENCY_TESTS=1 swift test --no-parallel --filter …), so
// the acceptance line is still enforced — on a quiet machine. See the twin
// note in EncodeDrainNearRealtimeTests.swift.

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SynapseKit
import SubstrateTypes
import QueueKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite(
    "Dual-Path Intake — semantic recall is lit for captured content",
    .enabled(
        if: ProcessInfo.processInfo.environment["GLK_LATENCY_TESTS"] == "1",
        "Latency-assertion suite — meaningless under parallel-suite CPU saturation; run via make test's isolated pass or GLK_LATENCY_TESTS=1 swift test --filter EncodeIntakeTests (see file header)"))
struct EncodeIntakeTests {

    static let writeInstant = Date(timeIntervalSince1970: 1_800_000_000)

    // MARK: - Helpers

    /// Provision a GLK estate (mounts Corpus + VectorStore + the dedicated
    /// encode queue with its drain worker), returning the kit and handle.
    func provisionGLKEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-encode-intake-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let params = EstateProvisionParams(
            estateName: "Encode Intake Test Estate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            lifetime: .ephemeral
        )
        // .deterministic embedding model needs no model asset and is reproducible.
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner, params: params,
            embeddingModels: [.deterministic], now: fixedReferenceTime)
        return (kit, handle)
    }

    /// A hybrid recall request with the given query text.
    func hybridRequest(query: String, limit: Int = 50) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: recallAllActive(),
            mode: .hybrid,
            scoring: .raw,
            limit: limit,
            fallback: .failClosed,
            queryText: query,
            origin: .internal
        )
    }

    func captureFrame(_ content: String) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "encode-intake-tests",
            latticeAnchor: .udc("000"),
            addedBy: "encode-intake-tests",
            embeddingModelID: "test-model-v1"
        )
    }
}
