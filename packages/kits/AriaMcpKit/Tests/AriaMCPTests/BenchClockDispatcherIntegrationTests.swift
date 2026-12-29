// BenchClockDispatcherIntegrationTests.swift: the ToolDispatcher's benchClock reflects the environment it was built with.
import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import AriaMCPTestSupport
@testable import AriaMCP

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

// MARK: - B. ToolDispatcher integration

// Provisions an in-memory GLK estate and wraps it in a
// ToolDispatcher built with the given environment dict. Mirrors
// ImpatientCaptureTests.makeDispatcherOnGLKEstate(), except for the owner
// and estate names and the environment injected at the ToolDispatcher
// init site, so tests can activate or deactivate the bench clock seam.
private func makeDispatcherWithEnvironment(
    _ environment: [String: String] = ProcessInfo.processInfo.environment
) async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "bench-clock-tests")
    let storage = InMemoryStorage(
        configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    let state = try await EstateDatabaseClassifier.classify(storage: storage)
    guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
    let params = EstateProvisionParams(
        estateName: "BenchClock Test Estate",
        kind: .glk,
        zoomWindowLow: 1,
        zoomWindowHigh: 10,
        frameworkProfile: "KnowledgeWork",
        syncMode: .none, lifetime: .ephemeral
    )
    let handle = try await kit.provision(
        newDatabase: newDatabase, storage: storage, owner: owner, params: params,
        embeddingModels: [.deterministic], now: pinnedCaptureInstant)
    // Supply the environment dict so benchClock.isPinned reflects it
    // rather than ProcessInfo.processInfo.environment.
    let dispatcher = ToolDispatcher(kit: kit, handle: handle, environment: environment)
    return (dispatcher, kit, handle)
}

@Suite("BenchClock — ToolDispatcher integration")
struct BenchClockDispatcherIntegrationTests {

    /// A dispatcher built with MOOT_BENCH_EPOCH_NOW set must have isPinned == true.
    @Test func dispatcherPinsPinnedClock() async throws {
        let env = [BenchClock.envKey: "2026-07-25T06:00:00Z"]
        let (dispatcher, kit, handle) = try await makeDispatcherWithEnvironment(env)
        defer { Task { try? await kit.close(handle) } }

        #expect(dispatcher.benchClock.isPinned,
            "dispatcher built with bench epoch env must have benchClock.isPinned == true")
    }

    /// A dispatcher built without MOOT_BENCH_EPOCH_NOW must have isPinned == false.
    @Test func dispatcherWallClockWithoutEnv() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcherWithEnvironment([:])
        defer { Task { try? await kit.close(handle) } }

        #expect(!dispatcher.benchClock.isPinned,
            "dispatcher built without bench epoch env must have benchClock.isPinned == false")
    }
}
