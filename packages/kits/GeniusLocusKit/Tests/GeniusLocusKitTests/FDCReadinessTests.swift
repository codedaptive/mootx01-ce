// FDCReadinessTests.swift
//
// The FDC classifier's first touch must not park the Swift cooperative pool.
// `OffPoolOnceLoader` runs the load on a Dispatch queue and suspends its
// callers; `EstateCoordinator.open` awaits it. FDCReadiness.swift gives the
// rationale.

import Testing
import Foundation
import Dispatch
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("FDC readiness: the classifier's first touch runs off the cooperative pool")
struct FDCReadinessTests {

    /// Counts load invocations across threads.
    private final class Counter: @unchecked Sendable {
        private let lock = NSLock()
        private var value = 0
        func increment() { lock.withLock { value += 1 } }
        var count: Int { lock.withLock { value } }
    }

    /// Far more awaiters than the cooperative pool has threads, so a loader
    /// that blocked its callers' threads would leave none for the sentinel.
    private static let awaiterCount = max(64, ProcessInfo.processInfo.activeProcessorCount * 4)

    @Test("callers awaiting a blocking load leave the pool free for other work")
    func awaitersDoNotParkThePool() async throws {
        // The load blocks until a sentinel task, scheduled AFTER every
        // awaiter, signals it. If the awaiters held pool threads while the
        // load ran, the sentinel could never be scheduled and the load would
        // run out its wait instead of being released.
        let release = DispatchSemaphore(value: 0)
        let released = Counter()
        let loads = Counter()
        let loader = OffPoolOnceLoader(label: "fdc-readiness-tests.pool") {
            loads.increment()
            if release.wait(timeout: .now() + 20) == .success { released.increment() }
        }

        await withTaskGroup(of: Void.self) { group in
            for _ in 0..<Self.awaiterCount {
                group.addTask { await loader.ensureLoaded() }
            }
            group.addTask { release.signal() }
        }

        #expect(released.count == 1,
            "the sentinel ran while the load was in flight: awaiters suspended instead of parking pool threads")
        #expect(loads.count == 1, "the load runs exactly once for every concurrent awaiter")
        #expect(loader.isLoaded)
    }

    @Test("a call after the load finished returns without running it again")
    func loadedGateReturnsAtOnce() async {
        let loads = Counter()
        let loader = OffPoolOnceLoader(label: "fdc-readiness-tests.once") { loads.increment() }
        #expect(!loader.isLoaded)
        await loader.ensureLoaded()
        await loader.ensureLoaded()
        #expect(loads.count == 1)
        #expect(loader.isLoaded)
    }

    @Test("opening an estate loads the FDC bundle through the readiness gate")
    func provisionAwaitsTheGate() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let params = EstateProvisionParams(
            estateName: "FDC Readiness Estate", kind: .glk,
            zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
            syncMode: .none)
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "fdc-readiness-tests"),
            params: params, embeddingModels: [.deterministic], now: fixedReferenceTime)
        // The gate is process-wide and `EstateCoordinator.open` is its only
        // caller, so an earlier test's open may have loaded it. It still
        // reads loaded only if open awaits it: with the await removed nothing
        // in the process starts the gate.
        #expect(GeniusLocusKit.fdcReadiness.isLoaded,
            "provision must await the FDC readiness gate before the estate is admitted")
        try await kit.close(handle)
    }
}
