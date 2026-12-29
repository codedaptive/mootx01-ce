// SchemaLedgerVersionTests.swift
//
// `Storage.schemaLedgerVersion(for:)` on InMemory, and `currentSchemaVersion(for:)`
// beside it (S-195 / S-213). InMemory holds no ledger table; its ledger exists
// once an `open` or `migrate` on the instance has passed table-name validation,
// the point at which the SQL backends run the ledger DDL, and from then on unless
// an enclosing transaction rolls back and restores the absence. A never-opened
// instance and one whose only open was refused at table-name validation are
// absent; a refusal after validation (a ladder hole, a failed hop) leaves the
// ledger present.
//
// The SQLite cases for a damaged ledger, a non-integer row and a closed connection
// have no InMemory form: the backend has no table to damage and no connection.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

/// `t(id text pk, n integer)`: the one table the schemas declare.
private let tableT = TableDeclaration(name: "t", columns: [.text("id"), .int("n")], primaryKey: ["id"])

private func makeInMemoryStorage() -> InMemoryStorage {
    InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
}

/// The value `body` returns, or the `StorageError` it throws. Any other error is
/// recorded as an issue and returned as a backendError naming it, so a case can
/// read both members and assert on each without the first throw ending the test.
private func outcome<T>(_ body: () async throws -> T) async -> Result<T, StorageError> {
    do {
        return .success(try await body())
    } catch let error as StorageError {
        return .failure(error)
    } catch {
        Issue.record("expected a StorageError, got \(error)")
        return .failure(.backendError(underlying: "non-StorageError: \(error)"))
    }
}

/// Both reads for `kitID`: the new member and `currentSchemaVersion(for:)`.
private func bothReads(
    _ storage: any Storage, _ kitID: String
) async -> (ledger: Result<SchemaLedgerVersion, StorageError>, current: Result<Int, StorageError>) {
    let ledger = await outcome { try await storage.schemaLedgerVersion(for: kitID) }
    let current = await outcome { try await storage.currentSchemaVersion(for: kitID) }
    return (ledger, current)
}

struct SchemaLedgerVersionInMemoryTests {

    /// G3. A never-opened instance has no ledger: absent, and 0.
    @Test func neverOpenedIsAbsent() async throws {
        let storage = makeInMemoryStorage()
        let reads = await bothReads(storage, "k")
        #expect(reads.ledger == .success(.absent))
        #expect(reads.current == .success(0))
        let second = await outcome { try await storage.schemaLedgerVersion(for: "k") }
        #expect(second == .success(.absent))
    }

    /// G4. After kit `a` opens at version 1, `a` reads version 1 and `b`, which has
    /// no row, reads version 0, not absent.
    @Test func openedKitReadsItsVersionAndOtherKitReadsZero() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: SchemaDeclaration(kitID: "a", version: 1, tables: [tableT]))
        let a = await bothReads(storage, "a")
        #expect(a.ledger == .success(.version(1)))
        #expect(a.current == .success(1))
        let b = await bothReads(storage, "b")
        #expect(b.ledger == .success(.version(0)))
        #expect(b.current == .success(0))
    }

    /// G5. A version-0 schema records no version, but the open passed validation,
    /// so the ledger exists and the answer is version 0, not absent.
    @Test func openAtVersionZeroIsVersionZeroNotAbsent() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: SchemaDeclaration(kitID: "k", version: 0, tables: [tableT]))
        let reads = await bothReads(storage, "k")
        #expect(reads.ledger == .success(.version(0)))
        #expect(reads.current == .success(0))
    }

    /// G6. migrate on a fresh instance that was never opened creates the ledger and
    /// stamps the kit.
    @Test func migrateWithoutOpenReadsVersionOne() async throws {
        let storage = makeInMemoryStorage()
        try await storage.migrate(to: SchemaDeclaration(kitID: "k", version: 1, tables: [tableT]))
        let reads = await bothReads(storage, "k")
        #expect(reads.ledger == .success(.version(1)))
        #expect(reads.current == .success(1))
    }


    /// G7. An open refused for an invalid table name does not pass validation, so
    /// the ledger stays absent.
    @Test func refusedOpenLeavesLedgerAbsent() async throws {
        let storage = makeInMemoryStorage()
        let bad = TableDeclaration(name: "a.b", columns: [.text("id")], primaryKey: ["id"])
        let refusal = await outcome { try await storage.open(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [bad])) }
        if case .failure(let error) = refusal {
            #expect(error == .invalidIdentifier(name: "a.b"))
        } else {
            Issue.record("open with table a.b must be refused")
        }
        let reads = await bothReads(storage, "k")
        #expect(reads.ledger == .success(.absent))
        #expect(reads.current == .success(0))
    }
}

/// G13. A conformer that does not implement the member gets the protocol default,
/// featureGated("schemaLedgerVersion"). `DefaultsOnlyStorage` is declared in
/// TableExistsTests.swift and forwards only the required members it names.
struct SchemaLedgerVersionDefaultTests {

    @Test func defaultSchemaLedgerVersionIsFeatureGated() async throws {
        let storage: any Storage = DefaultsOnlyStorage(wrapping: makeInMemoryStorage())
        let result = await outcome { try await storage.schemaLedgerVersion(for: "k") }
        #expect(result == .failure(.featureGated(feature: "schemaLedgerVersion")))
    }
}
