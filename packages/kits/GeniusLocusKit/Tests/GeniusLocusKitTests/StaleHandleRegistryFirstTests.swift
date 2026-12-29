// StaleHandleRegistryFirstTests.swift
//
// SPEC B-2: every verb resolves the handle through the registry first, so a
// stale handle raises `estateNotOpen`, whatever else the kit still holds for it.
//
// Rust twin: rust/tests/stale_handle_registry_first_tests.rs
// (`sweep_reindex_missing_refuses_stale_handle`).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

enum RegistryFirstStaleness: String, CaseIterable, Sendable {
    /// Opened with a Corpus, then closed.
    case closed
    /// Provisioned on another kit; this kit never opened it.
    case neverOpened
    /// The close window: registry entry gone, Corpus still registered.
    case midClose
}

@Suite("stale handle: registry first")
struct StaleHandleRegistryFirstTests {

    private func provision(on kit: GeniusLocusKit) async throws -> EstateHandle {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        return try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "stale-handle-registry-first-tests"),
            params: EstateProvisionParams(
                estateName: "Stale Handle Registry First Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: fixedReferenceTime)
    }

    @Test(arguments: RegistryFirstStaleness.allCases)
    func reindexMissingDrawersRefusesStaleHandle(_ staleness: RegistryFirstStaleness) async throws {
        let kit = GeniusLocusKit()
        let handle: EstateHandle
        switch staleness {
        case .closed:
            handle = try await provision(on: kit)
            #expect(await kit.corpusKits[handle] != nil, "the closed estate had a Corpus")
            try await kit.close(handle)
        case .neverOpened:
            handle = try await provision(on: GeniusLocusKit())
        case .midClose:
            handle = try await provision(on: kit)
            await kit.dropRegistryEntry(handle)
            #expect(await kit.corpusKits[handle] != nil, "the Corpus outlives the registry entry")
        }
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            _ = try await kit.reindexMissingDrawers(
                handle: handle, now: Date(), retrainTail: false, among: nil, drainWaitBudget: nil)
        }
    }
}

private extension GeniusLocusKit {
    // `close` drops the registry entry before the Corpus; this holds that window open.
    func dropRegistryEntry(_ handle: EstateHandle) { registry[handle] = nil }
}
