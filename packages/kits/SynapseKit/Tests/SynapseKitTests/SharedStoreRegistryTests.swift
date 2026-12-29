// SharedStoreRegistryTests.swift
//
// One VectorStore per storage: `VectorStore.shared(for:sidecarURL:)` keyed on
// the storage instance.
//   - two openers on one storage get the same store
//   - two storages get two stores
//   - the registry holds neither the storage nor the store alive, and drops
//     the entries of released stores, so it does not grow without bound
//   - a store kept alive past its storage's other references is still that
//     storage's store, and a new storage gets a store of its own
//   - concurrent openers on one storage, released together, get one store
//   - a second opener asking for a different sidecar is refused; sidecars
//     are compared as lexically normalised absolute paths
//
// Twin: rust/src/vector_store/shared_registry_tests.rs.
// The sidecar cases are in SharedStoreRegistryTests+Sidecars.swift; the helpers
// in SharedStoreRegistryTests+Fixtures.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit

@Suite("One VectorStore per storage", .scratchDirectory)
struct SharedStoreRegistryTests {

    @Test func twoOpenersOnOneStorageGetTheSameStore() throws {
        let storage = inMemory()
        let a = try VectorStore.shared(for: storage)
        let b = try VectorStore.shared(for: storage)
        #expect(a === b, "one storage must have one store")
    }

    @Test func twoStoragesGetTwoStores() throws {
        let a = try VectorStore.shared(for: inMemory())
        let b = try VectorStore.shared(for: inMemory())
        #expect(a !== b, "distinct storages must not share a store")
    }

    @Test func aReleasedStoreIsFreedAndItsEntryDropped() throws {
        // The registry is process-wide and other suites run in parallel, so
        // the bound is checked against a margin rather than an exact count:
        // 200 storages opened and released one at a time must not leave 200
        // entries behind.
        final class WeakBox<T: AnyObject> { weak var value: T?; init(_ v: T) { value = v } }
        var freedStores: [WeakBox<VectorStore>] = []
        var freedStorages: [WeakBox<InMemoryStorage>] = []
        for _ in 0..<200 {
            let storage = inMemory()
            let store = try VectorStore.shared(for: storage)
            freedStores.append(WeakBox(store))
            freedStorages.append(WeakBox(storage))
        }
        #expect(freedStores.allSatisfy { $0.value == nil }, "the registry kept a store alive")
        #expect(freedStorages.allSatisfy { $0.value == nil }, "the registry kept a storage alive")

        let entries = VectorStore.sharedRegistryEntryCount()
        #expect(entries < 50, "registry grew with released stores: \(entries) entries")
    }

    @Test func aRetainedStoreStaysItsStoragesStoreAndANewStorageGetsItsOwn() async throws {
        // The store holds its storage, so the store keeps storage A alive
        // after the test drops its own reference to A.
        var storageA: InMemoryStorage? = inMemory()
        let storeA = try VectorStore.shared(for: storageA!)
        storageA = nil

        let storageB = inMemory()
        let storeB = try VectorStore.shared(for: storageB)
        #expect(storeA !== storeB, "a new storage was handed the retained store of another storage")
        #expect(await storeB.storage as AnyObject === storageB,
                "the new storage's store is not bound to the new storage")

        // Storage A, reached through its retained store, still resolves to
        // store A: the registry entry outlived the caller's storage reference.
        let retainedStorage = try #require(await storeA.storage as? InMemoryStorage)
        #expect(try VectorStore.shared(for: retainedStorage) === storeA)
        #expect(retainedStorage !== storageB)
    }

    @Test func concurrentOpenersOnOneStorageGetOneStore() async throws {
        // Several trials, each on a fresh storage, so the create path (not
        // only the lookup of an existing store) is raced every time.
        let openers = 16
        for trial in 0..<20 {
            let storage = inMemory()
            let gate = StartGate(parties: openers)
            let stores = try await withThrowingTaskGroup(of: VectorStore.self) { group in
                for _ in 0..<openers {
                    group.addTask {
                        await gate.arriveAndWait()
                        return try VectorStore.shared(for: storage)
                    }
                }
                var out: [VectorStore] = []
                for try await store in group { out.append(store) }
                return out
            }
            #expect(stores.count == openers)
            #expect(stores.allSatisfy { $0 === stores[0] },
                    "trial \(trial): concurrent openers got different stores")
        }
    }
}
