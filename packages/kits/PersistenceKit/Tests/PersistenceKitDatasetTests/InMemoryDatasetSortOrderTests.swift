// InMemoryDatasetSortOrderTests.swift

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport

// MARK: - Dataset sort order on InMemory (PERSISTENCEKIT_SPEC I-26)

/// The InMemory dataset store orders by the dataset sort order: the PK
/// pre-sort, `queryRows` ORDER BY (with pagination and a projection that
/// omits the ORDER BY column) and `columnStats` min/max.
@Suite("InMemory dataset: dataset sort order", .persistenceScratchDirectory)
struct InMemoryDatasetSortOrderTests {

    /// Ascending in the dataset sort order: NULL, numbers by exact value with
    /// NaN after +inf, then text by UTF-8 bytes.
    private static let ascending: [TypedValue] = [
        .null, .float(-.infinity), .int(-1), .float(-0.0), .float(0.5), .int(1), .float(1.0),
        .int(9_007_199_254_740_993), .float(.infinity), .float(.nan), .text("10"), .text("9"),
    ]

    private func load() async throws -> (any DatasetStore, UUID) {
        let ds = makeInMemory().datasetStore
        let id = UUID()
        try await ds.createDataset(id: id, schema: DatasetSchema(columns: [
            ColumnDeclaration(name: "k", type: .float, nullable: true),
            ColumnDeclaration(name: "pos", type: .int, nullable: false),
        ], primaryKeyColumn: "k"), indexes: [])
        let rows: [[String: TypedValue]] = Self.ascending.enumerated().reversed().map { pos, k in
            ["k": k, "pos": .int(Int64(pos))]
        }
        try await ds.appendRows(id: id, rows: rows)
        return (ds, id)
    }

    private func positions(_ rows: [StorageRow]) -> [Int64] {
        rows.compactMap { if case .int(let p) = $0["pos"] { return p } else { return nil } }
    }

    @Test func orderByAscendingAndDescendingFollowTheDatasetSortOrder() async throws {
        let (ds, id) = try await load()
        let k = Column(table: "", name: "k")
        let up = try await ds.queryRows(id: id, predicate: nil,
                                        orderBy: [OrderClause(column: k, direction: .ascending)],
                                        limit: nil, offset: nil, columns: nil)
        #expect(positions(up) == Array(0..<Int64(Self.ascending.count)))
        let down = try await ds.queryRows(id: id, predicate: nil,
                                          orderBy: [OrderClause(column: k, direction: .descending)],
                                          limit: nil, offset: nil, columns: nil)
        #expect(positions(down) == Array((0..<Int64(Self.ascending.count)).reversed()))
    }

    @Test func paginationAndProjectionApplyAfterTheSort() async throws {
        let (ds, id) = try await load()
        let page = try await ds.queryRows(
            id: id, predicate: nil,
            orderBy: [OrderClause(column: Column(table: "", name: "k"), direction: .ascending)],
            limit: 3, offset: 7, columns: ["pos"])
        #expect(positions(page) == [7, 8, 9])
        #expect(page.allSatisfy { $0["k"] == nil })
    }

    @Test func negativeLimitMeansNoLimitAsOnSQLite() async throws {
        let (ds, id) = try await load()
        let all = try await ds.queryRows(
            id: id, predicate: nil,
            orderBy: [OrderClause(column: Column(table: "", name: "k"), direction: .ascending)],
            limit: -1, offset: 2, columns: nil)
        #expect(positions(all) == Array(2..<Int64(Self.ascending.count)))
    }

    @Test func columnStatsMinAndMaxFollowTheDatasetSortOrder() async throws {
        let (ds, id) = try await load()
        let stats = try await ds.columnStats(id: id, column: "k")
        #expect(stats.min == .float(-.infinity))
        #expect(stats.max == .text("9"))
        #expect(stats.nullCount == 1)
    }
}
