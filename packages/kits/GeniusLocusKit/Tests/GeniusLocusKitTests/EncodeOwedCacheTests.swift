// EncodeOwedCacheTests.swift
//
// The drain-status poll does not read every drawer page on each call. The
// unqueued-owed count behind the `corpus_encode` lane runs a drawer count whose
// predicates no index answers, so a status poll computes it only when the
// encode queue is empty, and reuses it while it is younger than
// `encodeOwedCacheTTL` and the indexed and blocked counts are unchanged.
//
// Rust twin: encode_owed_cache_tests.rs.

import Testing
import Foundation
import LocusKit
@testable import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

/// Mutable wall clock shared with the kit's `owedClock`.
private final class ManualClock: @unchecked Sendable {
    private let lock = NSLock()
    private var current = Date(timeIntervalSince1970: 1_700_000_000)
    func now() -> Date { lock.lock(); defer { lock.unlock() }; return current }
    func advance(_ seconds: TimeInterval) {
        lock.lock(); current = current.addingTimeInterval(seconds); lock.unlock()
    }
}

@Suite("encode: unqueued-owed count cache")
struct EncodeOwedCacheTests {
    private static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    private let owner = OwnerCredentials(ownerIdentifier: "encode-owed-cache-tests")

    /// An estate with four row-only drawers (owed, never queued) and a manual clock.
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
            storage: storage, owner: owner, params: params, embeddingModels: [.deterministic], now: fixedReferenceTime)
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
    func aNonEmptyQueueSkipsTheDrawerCount() async throws {
        let (kit, handle, _) = try await makeKit()
        let before = await kit.owedCountCallCount()
        for (pending, inFlight) in [(3, 0), (0, 2), (1, 1)] {
            let owed = try await kit.encodeUnqueuedOwedForStatus(
                handle, pending: pending, inFlight: inFlight, indexed: 0, blocked: 0)
            #expect(owed == 0, "a queued lane reports no extra owed count")
        }
        #expect(await kit.owedCountCallCount() == before, "no drawer count while jobs are queued")
    }

    @Test
    func anEmptyQueueCountsAtMostOncePerTTL() async throws {
        let (kit, handle, clock) = try await makeKit()
        let first = try await lane(kit, handle)
        #expect(await kit.owedCountCallCount() == 1)
        #expect(first.pending >= 4, "owed drawers show as pending")
        _ = try await lane(kit, handle)
        _ = try await lane(kit, handle)
        #expect(await kit.owedCountCallCount() == 1, "polls inside the TTL reuse the count")

        clock.advance(GeniusLocusKit.encodeOwedCacheTTL + 1)
        _ = try await lane(kit, handle)
        #expect(await kit.owedCountCallCount() == 2, "an aged count is recomputed")
    }

    @Test
    func queueActivityInvalidatesTheCacheAndOwedDrawersKeepTheLaneUnsettled() async throws {
        let (kit, handle, _) = try await makeKit()
        _ = try await lane(kit, handle)
        #expect(await kit.owedCountCallCount() == 1)

        // A poll that saw a busy queue drops the cached count ...
        _ = try await kit.encodeUnqueuedOwedForStatus(
            handle, pending: 2, inFlight: 0, indexed: 0, blocked: 0)
        // ... so the first poll after the queue empties counts again.
        let after = try await lane(kit, handle)
        #expect(await kit.owedCountCallCount() == 2, "non-zero to zero recomputes")
        #expect(after.isDraining, "owed drawers keep the lane draining")
        #expect(!DrainStatus.encodeSettled(try await kit.drainStatuses(handle, now: Self.captureNow)))
    }
}
