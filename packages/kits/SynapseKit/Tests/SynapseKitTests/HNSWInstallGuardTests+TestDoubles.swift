// HNSWInstallGuardTests+TestDoubles.swift
//
// Storage, counters and the RNG used by HNSWInstallGuardTests. The suite: HNSWInstallGuardTests.swift.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// Holds a committed transaction before its caller applies session effects.
final class ColdCacheHoldStorage: Storage, Sendable {
    private let backing: any Storage
    private let armed = Mutex(false)
    private let gate = AsyncStream<Void>.makeStream()

    init(backing: any Storage) { self.backing = backing }
    var configuration: EstateConfiguration { backing.configuration }
    var rowStore: any RowStore { backing.rowStore }
    var blobStore: any BlobStore { backing.blobStore }
    var auditLog: any AuditLog { backing.auditLog }
    var observer: any StorageObserver { backing.observer }
    func open(schema: SchemaDeclaration) async throws { try await backing.open(schema: schema) }
    func close() async { await backing.close() }
    func currentSchemaVersion() async throws -> Int { try await backing.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await backing.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await backing.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await backing.migrate(to: schema) }
    func arm() { armed.withLock { $0 = true } }
    func release() { gate.continuation.yield(()) }

    func transaction<T: Sendable>(
        isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        let hold = armed.withLock { value in
            let result = value
            value = false
            return result
        }
        let result = try await backing.transaction(isolation: isolation, block)
        if hold {
            for await _ in gate.stream { break }
        }
        return result
    }
}

final class NotificationCounter: Sendable {
    private let state = Mutex(0)

    func increment() { state.withLock { $0 += 1 } }
    var value: Int { state.withLock { $0 } }
}

// MARK: - AttemptCounter

/// Counts the rebuild attempts the gate 8 to 11 probes see.
actor AttemptCounter {
    /// Attempts counted so far.
    private(set) var count = 0

    /// Count one attempt and return its 1-based number.
    func next() -> Int {
        count += 1
        return count
    }
}

// MARK: - StampRecord

/// The tested model's HNSW membership stamp on both sides of the publish
/// the hook of gate 11 or gate 13 runs.
actor StampRecord {
    /// The stamp before the hook's publish; nil until the hook runs.
    private(set) var before: VectorStore.HNSWMembershipStamp?
    /// The stamp after the hook's publish; nil until the hook runs.
    private(set) var after: VectorStore.HNSWMembershipStamp?

    /// Record both stamps.
    func record(before: VectorStore.HNSWMembershipStamp, after: VectorStore.HNSWMembershipStamp) {
        self.before = before
        self.after = after
    }
}

// MARK: - SplitMix64IG (local copy to avoid cross-suite symbol collision)

/// SplitMix64 RNG for reproducible vector generation (same algorithm as the
/// HNSW suites), named for this suite.
struct SplitMix64IG {
    var state: UInt64

    mutating func next() -> UInt64 {
        state &+= 0x9e3779b97f4a7c15
        var z = state
        z = (z ^ (z >> 30)) &* 0xbf58476d1ce4e5b9
        z = (z ^ (z >> 27)) &* 0x94d049bb133111eb
        return z ^ (z >> 31)
    }

    /// Uniform Float in [-1, 1].
    mutating func nextFloat() -> Float {
        let bits = UInt32(truncatingIfNeeded: next() >> 33)
        let f = Float(bits) / Float(UInt32.max)
        return f * 2.0 - 1.0
    }
}
