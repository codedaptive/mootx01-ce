// ContainerFingerprintStoreTests+ConcurrentWriters.swift

import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

extension ContainerFingerprintStoreTests {
    // MARK: - Concurrent writers (LOCUSKIT_SPEC B-7b)

    /// Two writers OR different adjective bits into one room at once, one bit
    /// per call, 31 calls each. `writerA` and `writerB` may be one store (its
    /// awaits reenter the actor between a read and a write) or two stores on
    /// two connections to one file (two processes). `wing` names the
    /// container: the live PostgreSQL case passes a fresh one per run, since
    /// a reused database already holds every bit under a fixed name.
    static func orConcurrently(_ writerA: ContainerFingerprintStore,
                               _ writerB: ContainerFingerprintStore, wing: String = "w") async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        try await withThrowingTaskGroup(of: Void.self) { group in
            group.addTask { for bit in 0..<31 { try await writerA.orIn(wing: wing, room: "r", adjective: 1 << bit, operational: 0, provenance: 0, now: now) } }
            group.addTask { for bit in 31..<62 { try await writerB.orIn(wing: wing, room: "r", adjective: 1 << bit, operational: 0, provenance: 0, now: now) } }
            try await group.waitForAll()
        }
    }

    /// Two writers AND different cleared bits into one room's operationalAND
    /// at once, after an OR-in that set every bit, in `wing`'s room "r".
    static func andConcurrently(_ writerA: ContainerFingerprintStore,
                                _ writerB: ContainerFingerprintStore, wing: String = "w") async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        try await writerA.orIn(wing: wing, room: "r", adjective: 0, operational: -1, provenance: 0, now: now)
        try await withThrowingTaskGroup(of: Void.self) { group in
            group.addTask { for bit in 0..<31 { try await writerA.andInOperational(wing: wing, room: "r", operational: ~(Int64(1) << bit), now: now) } }
            group.addTask { for bit in 31..<62 { try await writerB.andInOperational(wing: wing, room: "r", operational: ~(Int64(1) << bit), now: now) } }
            try await group.waitForAll()
        }
    }

    static let allOrBits: Int64 = (1 << 62) - 1

    @Test("concurrent orIn on one store keeps every bit (actor reentrancy)")
    func concurrentOrInOneStore() async throws {
        let (store, url) = try await makeStore()
        try await Self.orConcurrently(store, store)
        #expect(try await store.get(wing: "w", room: "r")?.adjective == Self.allOrBits)
        #expect(try await store.get(wing: "w", room: ContainerFingerprintStore.wingRollupRoom)?.adjective == Self.allOrBits)
    }

    @Test("concurrent orIn from two connections to one file keeps every bit")
    func concurrentOrInTwoConnections() async throws {
        let url = TestStorage.tempURL()
        let a = try await ContainerFingerprintStore(storage: TestStorage.sqlite(url))
        let b = try await ContainerFingerprintStore(storage: TestStorage.sqlite(url))
        try await Self.orConcurrently(a, b)
        #expect(try await a.get(wing: "w", room: "r")?.adjective == Self.allOrBits)
        #expect(try await b.get(wing: "w", room: ContainerFingerprintStore.wingRollupRoom)?.adjective == Self.allOrBits)
    }

    @Test("concurrent andInOperational from two connections clears every bit")
    func concurrentAndInTwoConnections() async throws {
        let url = TestStorage.tempURL()
        let a = try await ContainerFingerprintStore(storage: TestStorage.sqlite(url))
        let b = try await ContainerFingerprintStore(storage: TestStorage.sqlite(url))
        try await Self.andConcurrently(a, b)
        #expect(try await a.get(wing: "w", room: "r")?.operationalAnd == ~Self.allOrBits)
        #expect(try await b.get(wing: "w", room: ContainerFingerprintStore.wingRollupRoom)?.operationalAnd == ~Self.allOrBits)
    }

    @Test("andInOperational on a container with no row writes nothing")
    func andInOnAbsentContainerWritesNothing() async throws {
        let (store, url) = try await makeStore()
        try await store.andInOperational(wing: "w", room: "absent", operational: 0,
                                         now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(try await store.get(wing: "w", room: "absent") == nil)
        #expect(try await store.get(wing: "w", room: ContainerFingerprintStore.wingRollupRoom) == nil)
    }
}
