// ShadowMutationTransactionTests+Refusals.swift
//
// Admission and refusals: the forms a refusal takes. Forward refusals are
// PersistenceKit storage errors; participants on a closed session and writes to
// SynapseKit's own tables are refused, each with no I/O. `.asOf` reads, claims
// into foreign storage and a value-type Storage: +StorageRefusals.
//
// Shared fixtures (the row tap, `TapStorage`, latches and holds, the registry and
// token readers): SynapseKitTestSupport+*.swift. The suite and its traits:
// ShadowMutationTransactionTests.swift.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowMutationTransactionTests {

    @Test("forward refusals are PersistenceKit storage errors",
          arguments: ShadowMutationBackend.allCases)
    func forwardRefusalIsStorageError(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let hold = Hold()
        tap.tap.on(.write, "vector_generations") { await hold.arrive() }
        let overlap = Cell<(any Error)?>(nil)
        let owned = Cell<(any Error)?>(nil)
        await #expect(throws: SynapseKitError.invalidPayload(Fixture.refused)) {
            try await store.withShadowMutationTransaction { rows in
                async let first = { () async throws -> [String: Int64] in
                    defer { hold.reached.open() }
                    return try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
                }()
                await hold.reached.wait()
                overlap.value = await caught { try await writeToken(rows, 1) }
                hold.release()
                _ = try await first
                owned.value = await caught {
                    try await rows.insert(table: "vectors", values: ["item_id": .text("direct")])
                }
            }
        }
        #expect(hold.fired)
        #expect(isTransactionConflict(overlap.value), "got \(String(describing: overlap.value))")
        #expect(!(overlap.value is SynapseKitError))
        #expect(owned.value as? StorageError == .transactionConflict(detail: Fixture.tableRefusal("vectors")))

        let escaped = Cell<(any RowStore)?>(nil)
        try await store.withShadowMutationTransaction { rows in escaped.value = rows }
        let rows = try #require(escaped.value)
        let closed = await caught { try await rows.count(table: "caller_tokens", where: nil) }
        #expect(isTransactionEnded(closed), "got \(String(describing: closed))")
        #expect(!(closed is SynapseKitError))
        let grouped = await caught {
            try await rows.countGrouped(table: "caller_tokens", groupBy: .column("name"), where: nil)
        }
        #expect(isTransactionEnded(grouped), "got \(String(describing: grouped))")
        #expect(!(grouped is SynapseKitError))
    }

    @Test("grouped counts forward to storage", arguments: ShadowMutationBackend.allCases)
    func groupedCountsForwardToStorage(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        try await store.withShadowMutationTransaction { rows in
            try await writeToken(rows, 1)
            for (name, value) in [("CORPUS", 1), ("alpha", 1), ("ignored", 2)] {
                try await rows.insert(table: "caller_tokens", values: ["name": .text(name), "value": .int(Int64(value))])
            }
            let groups = Cell<[RowGroupCount]?>(nil)
            let error = await caught {
                groups.value = try await rows.countGrouped(
                    table: "caller_tokens", groupBy: .asciiLowercased("name"),
                    where: .eq(Column(table: "caller_tokens", name: "value"), .int(1)))
            }
            #expect(error == nil, "got \(String(describing: error))")
            #expect(groups.value == [RowGroupCount(key: "alpha", count: 1), RowGroupCount(key: "corpus", count: 2)])
            #expect(tap.tap.calls(.countGrouped, table: "caller_tokens") == 1)
        }
    }

    @Test("participants with empty input on a closed session are refused with no I/O",
          arguments: ShadowMutationBackend.allCases)
    func closedSessionEmptyParticipantIsRefused(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let claims = VectorRepresentationClaims(storage: tap)
        let escaped = Cell<(any RowStore)?>(nil)
        try await store.withShadowMutationTransaction { rows in escaped.value = rows }
        let rows = try #require(escaped.value)
        let before = tap.tap.count
        var outcomes: [(String, (any Error)?)] = []
        outcomes.append(("begin", await caught { try await store.beginShadowGeneration(modelIDs: [], into: rows) }))
        outcomes.append(("publishRegistry", await caught {
            try await store.publishShadowRegistry(modelIDs: [], into: rows)
        }))
        outcomes.append(("abandon", await caught { try await store.abandonShadowGeneration(modelIDs: [], into: rows) }))
        outcomes.append(("payloads", await caught { try await store.addPayloads([], into: rows) }))
        outcomes.append(("clearOwned", await caught {
            try await store.clearOwnedShadowGeneration(modelID: Fixture.model, expectedGeneration: 1, into: rows)
        }))
        outcomes.append(("claimRegister", await caught {
            try await claims.registerClaim(consumer: "corpus", key: Fixture.key, now: Fixture.now, into: rows)
        }))
        outcomes.append(("claimRelease", await caught {
            try await claims.releaseClaim(consumer: "corpus", key: Fixture.key, into: rows)
        }))
        for (name, error) in outcomes {
            #expect(isInvalidPayload(error), "\(name): got \(String(describing: error))")
        }
        #expect(tap.tap.count == before)
        try await store.addPayloads([], into: tap.rowStore)
    }

    @Test("every write form to a SynapseKit table, in any ASCII case, is refused with no I/O",
          arguments: ShadowMutationBackend.allCases)
    func directWriteToSynapseTableIsRefused(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let forms: [(String, @Sendable (any RowStore, String) async throws -> Void)] = [
            ("insert", { rows, table in _ = try await rows.insert(table: table, values: [:]) }),
            ("upsert", { rows, table in _ = try await rows.upsert(table: table, values: [:], conflictColumns: ["id"]) }),
            ("update", { rows, table in _ = try await rows.update(table: table, values: [:], where: .isTrue) }),
            ("delete", { rows, table in _ = try await rows.delete(table: table, where: .isTrue) }),
            ("insertSync", { rows, table in _ = try await rows.insertSync(table: table, values: [:]) }),
            ("upsertSync", { rows, table in
                _ = try await rows.upsertSync(table: table, values: [:], conflictColumns: ["id"])
            }),
            ("deleteSync", { rows, table in _ = try await rows.deleteSync(table: table, where: .isTrue) }),
        ]
        let failures = Cell<[String]>([])
        let allowed = Cell<(readCount: Int, tokenWritten: Bool)?>(nil)
        await #expect(throws: SynapseKitError.invalidPayload(Fixture.refused)) {
            try await store.withShadowMutationTransaction { rows in
                var misses: [String] = []
                for owned in Fixture.ownedTables {
                    for spelled in [owned, owned.uppercased(), mixedCase(owned)] {
                        for (form, write) in forms {
                            let call = await innerCall(tap.tap) { try await write(rows, spelled) }
                            let accepted: [StorageError] = [
                                .transactionConflict(detail: Fixture.tableRefusal(spelled)),
                                .transactionConflict(detail: Fixture.tableRefusal(owned)),
                            ]
                            let refused = (call.error as? StorageError).map(accepted.contains) ?? false
                            if !refused || call.io != 0 {
                                misses.append("\(form) \(spelled): \(String(describing: call.error)), io \(call.io)")
                            }
                        }
                    }
                }
                failures.value = misses
                let read = try await rows.query(table: "vectors")
                try await writeToken(rows, 1)
                allowed.value = (read.count, true)
            }
        }
        #expect(failures.value.isEmpty, "not refused as stated: \(failures.value)")
        #expect(allowed.value?.tokenWritten == true, "a read of vectors and a caller-table write pass")
        #expect(try await storedToken(tap) == 0, "the refusals roll the session back")
    }
}
