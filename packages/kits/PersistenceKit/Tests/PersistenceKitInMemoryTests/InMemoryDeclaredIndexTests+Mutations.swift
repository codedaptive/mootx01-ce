// InMemoryDeclaredIndexTests+Mutations.swift
//
// InMemoryDeclaredIndexTests: row writes keep the index exact. The suite and its fixtures are in InMemoryDeclaredIndexTests.swift.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

extension InMemoryDeclaredIndexTests {

    // MARK: - Mutation sites keep the index exact

    @Test func insertedRowIsFoundThroughTheIndex() async throws {
        let storage = try await docsStore()
        var row = docRow(0)
        row["id"] = .text("d8")
        row["source_id"] = .text("s9")
        _ = try await storage.rowStore.insert(table: "docs", values: row)
        let (rows, visited) = try await queryVisits(storage, source("s9"))
        #expect(ids(rows) == ["d8"])
        #expect(visited == 1)
    }

    /// An upsert hit that rewrites the indexed column moves the row to the new value.
    @Test func upsertHitRewritingIndexedColumnMovesTheRow() async throws {
        let storage = try await docsStore()
        try await storage.rowStore.upsert(
            table: "docs", values: ["id": .text("d0"), "source_id": .text("s7")], conflictColumns: ["id"]
        )
        let (old, oldVisited) = try await queryVisits(storage, source("s0"))
        #expect(ids(old) == ["d1"], "the old value no longer names the rewritten row")
        #expect(oldVisited == 1)
        let (new, newVisited) = try await queryVisits(storage, source("s7"))
        #expect(ids(new) == ["d0"], "the new value names the rewritten row")
        #expect(newVisited == 1)
    }

    @Test func upsertMissIsFoundThroughTheIndex() async throws {
        let storage = try await docsStore()
        var row = docRow(0)
        row["id"] = .text("d8")
        row["source_id"] = .text("s9")
        try await storage.rowStore.upsert(table: "docs", values: row, conflictColumns: ["source_id"])
        let (rows, visited) = try await queryVisits(storage, source("s9"))
        #expect(ids(rows) == ["d8"])
        #expect(visited == 1)
    }

    /// An upsert miss on `source_id` whose id is held already displaces that
    /// row: the displaced row's old value no longer names it.
    @Test func upsertMissDisplacingARowDropsItsIndexEntries() async throws {
        let storage = try await docsStore()
        var row = docRow(0)
        row["source_id"] = .text("s9")
        try await storage.rowStore.upsert(table: "docs", values: row, conflictColumns: ["source_id"])
        let (old, oldVisited) = try await queryVisits(storage, source("s0"))
        #expect(ids(old) == ["d1"])
        #expect(oldVisited == 1)
        let (new, newVisited) = try await queryVisits(storage, source("s9"))
        #expect(ids(new) == ["d0"])
        #expect(newVisited == 1)
        #expect(try await storage.rowStore.count(table: "docs", where: nil) == 8)
    }

    @Test func updateRewritingIndexedColumnMovesTheRow() async throws {
        let storage = try await docsStore()
        let updated = try await storage.rowStore.update(
            table: "docs", values: ["source_id": .text("s9")], where: .eq(col("id"), .text("d0"))
        )
        #expect(updated == 1)
        let (old, oldVisited) = try await queryVisits(storage, source("s0"))
        #expect(ids(old) == ["d1"])
        #expect(oldVisited == 1)
        let (new, newVisited) = try await queryVisits(storage, source("s9"))
        #expect(ids(new) == ["d0"])
        #expect(newVisited == 1)
    }

    @Test func deletedRowsLeaveTheIndex() async throws {
        let storage = try await docsStore()
        _ = try await storage.rowStore.delete(table: "docs", where: source("s1"))
        let (rows, visited) = try await queryVisits(storage, source("s1"))
        #expect(rows.isEmpty)
        #expect(visited == 0)
        #expect(try await storage.rowStore.count(table: "docs", where: nil) == 6)
    }
}
