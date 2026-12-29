// A corpus_encode lane read straight after a draining sweep answers 0, with no TTL wait.
// Rust twin: encode_owed_cache_sweep_tests.rs (a_read_straight_after_a_draining_sweep_answers_zero).

import Testing
import Foundation
import LocusKit
@testable import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

private final class ManualClock: @unchecked Sendable {
    private let lock = NSLock()
    private var current = Date(timeIntervalSince1970: 1_700_000_000)
    func now() -> Date { lock.lock(); defer { lock.unlock() }; return current }
}

@Suite("encode: owed count after a draining sweep")
struct EncodeOwedCacheSweepTests {
    private static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    private let owner = OwnerCredentials(ownerIdentifier: "encode-owed-cache-tests")

    private func makeKit() async throws -> (GeniusLocusKit, EstateHandle, ManualClock) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let params = EstateProvisionParams(
            estateName: "Encode Owed Cache Estate", kind: .glk,
            zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
            syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner, params: params, embeddingModels: [.deterministic], now: Self.captureNow)
        let frames = (0..<4).map { i in
            CaptureFrame(
                content: "Owed cache drawer number \(i) about niobium alloys.", channel: .typed,
                room: "encode-owed-cache-tests", latticeAnchor: .udc("000"),
                addedBy: "encode-owed-cache-tests", embeddingModelID: "test-model-v1")
        }
        _ = try await kit.captureBatch(handle, frames, now: Self.captureNow)
        let clock = ManualClock()
        await kit.setOwedClock { clock.now() }
        return (kit, handle, clock)
    }

    private func lane(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> DrainStatus {
        let statuses = try await kit.drainStatuses(handle, now: Self.captureNow)
        return try #require(statuses.first { $0.name == DrainStatus.corpusEncodeName })
    }

    @Test
    func aReadStraightAfterADrainingSweepAnswersZero() async throws {
        let (kit, handle, _) = try await makeKit()
        defer { Task { try? await kit.close(handle) } }
        let before = try await lane(kit, handle)
        #expect(before.pending >= 4)
        #expect(await kit.owedCountCallCount() == 1)

        let estate = try await kit.estate(for: handle)
        let owedIDs = Set(try await estate.allDrawers()
            .filter { $0.content.hasPrefix("Owed cache drawer number ") }.map(\.id))
        #expect(owedIDs.count == 4)
        let corpus = try #require(await kit.corpusKits[handle])

        _ = try await kit.reindexMissing(handle: handle, now: Self.captureNow, retrainTail: false)
        try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(60))

        let after = try await lane(kit, handle)
        #expect(after.pending == 0)
        #expect(DrainStatus.encodeSettled(try await kit.drainStatuses(handle, now: Self.captureNow)))
        let indexed = try await corpus.indexedSourceIDs()
        let blocked = try await corpus.ingestBlockedOwed()
        #expect(indexed.intersection(owedIDs).count + blocked == 4)
    }
}
