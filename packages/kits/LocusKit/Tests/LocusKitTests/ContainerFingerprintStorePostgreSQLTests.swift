// ContainerFingerprintStorePostgreSQLTests.swift
//
// The container fingerprint's OR and AND updates on PostgreSQL, live, from
// two storages on one estate (two connection pools, as two processes hold
// them): every bit two concurrent writers fold in survives (LOCUSKIT_SPEC
// B-7b). On PostgreSQL a read-then-write outside a transaction loses the
// other writer's bit; the update takes the row lock first, inside one
// transaction.
//
// Gated on POSTGRES_TEST_URL; when it is absent each case returns early
// (still passes), so only the live log proves the cases ran.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitPostgreSQL
@testable import LocusKit

@Suite("ContainerFingerprintStore on PostgreSQL (live)", .serialized, .scratchDirectory)
struct ContainerFingerprintStorePostgreSQLTests {

    /// Two storages on the estate POSTGRES_TEST_URL names, each closed on
    /// every path: a connection dropped unclosed traps in a debug build.
    /// PostgreSQL does not read the configuration's estate id: one database
    /// is one estate, its tables in PersistenceKit's fixed schema `moot`, so
    /// earlier runs' rows are present and each case writes a fresh wing.
    private func withTwoStores(
        _ body: (ContainerFingerprintStore, ContainerFingerprintStore, String) async throws -> Void
    ) async throws {
        guard let cs = ProcessInfo.processInfo.environment["POSTGRES_TEST_URL"] else { return }
        let estate = UUID()
        let config = EstateConfiguration(estateID: estate, backend: .postgresql(connectionString: cs, poolSize: 2))
        let first = PostgreSQLStorage(configuration: config)
        let second = PostgreSQLStorage(configuration: config)
        do {
            let a = try await ContainerFingerprintStore(storage: first)
            let b = try await ContainerFingerprintStore(storage: second)
            try await body(a, b, "w-\(UUID().uuidString)")
        } catch {
            await first.close()
            await second.close()
            throw error
        }
        await first.close()
        await second.close()
    }

    @Test func liveConcurrentOrInKeepsEveryBit() async throws {
        try await withTwoStores { a, b, name in
            try await ContainerFingerprintStoreTests.orConcurrently(a, b, wing: name)
            let room = try await a.get(wing: name, room: "r")?.adjective
            let wing = try await b.get(wing: name, room: ContainerFingerprintStore.wingRollupRoom)?.adjective
            #expect(room == ContainerFingerprintStoreTests.allOrBits)
            #expect(wing == ContainerFingerprintStoreTests.allOrBits)
            print("liveConcurrentOrInKeepsEveryBit: room \(String(room ?? 0, radix: 16)) wing \(String(wing ?? 0, radix: 16))")
        }
    }

    @Test func liveConcurrentAndInClearsEveryBit() async throws {
        try await withTwoStores { a, b, name in
            try await ContainerFingerprintStoreTests.andConcurrently(a, b, wing: name)
            let room = try await a.get(wing: name, room: "r")?.operationalAnd
            let wing = try await b.get(wing: name, room: ContainerFingerprintStore.wingRollupRoom)?.operationalAnd
            #expect(room == ~ContainerFingerprintStoreTests.allOrBits)
            #expect(wing == ~ContainerFingerprintStoreTests.allOrBits)
            print("liveConcurrentAndInClearsEveryBit: room \(String(room ?? 0, radix: 16)) wing \(String(wing ?? 0, radix: 16))")
        }
    }
}
