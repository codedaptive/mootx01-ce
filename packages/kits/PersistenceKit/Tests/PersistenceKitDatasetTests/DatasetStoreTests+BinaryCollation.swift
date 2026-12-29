// DatasetStoreTests+BinaryCollation.swift

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension DatasetStoreTests {
    // MARK: - BINARY collation — TEXT ordering
    //
    // Discipline: dataset DDL never adds a COLLATE clause to TEXT columns, so
    // SQLite's default BINARY collation is preserved. ORDER BY on a TEXT column
    // uses byte order, not Unicode locale order. `TypedValueComparator.compare`
    // compares with `utf8.lexicographicallyPrecedes`, so every InMemory ordering path
    // matches SQLite BINARY.
    //
    //   BINARY byte order (UTF-8): uppercase letters (0x41-0x5A) < lowercase (0x61-0x7A).
    //   "B" = 0x42, "C" = 0x43, "a" = 0x61, "d" = 0x64
    //   → "Banana" < "Cherry" < "apple" < "date"
    //
    // `binaryCollation_textOrdering_sqlite`: asserts byte order on the SQLite backend.
    // `binaryCollation_textOrdering_inMemory`: asserts the same byte order on InMemory.
    // `binaryCollation_textOrdering_parity_inMemoryVsSQLite`: cross-backend parity with non-ASCII
    //   fixture strings ("Z" / "a" / "É") — both backends must return identical order.
    @Test func binaryCollation_textOrdering_sqlite() async throws {
        let storage = try makeSQLite()
        let ds = storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "label", type: .text, nullable: false)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])

        let rows: [[String: TypedValue]] = [
            ["label": .text("apple")],    // 0x61...
            ["label": .text("Banana")],   // 0x42...
            ["label": .text("Cherry")],   // 0x43...
            ["label": .text("date")],     // 0x64...
        ]
        try await ds.appendRows(id: id, rows: rows)

        let results = try await ds.queryRows(
            id: id,
            predicate: nil,
            orderBy: [OrderClause(column: Column(table: "", name: "label"), direction: .ascending)],
            limit: nil,
            offset: nil,
            columns: nil
        )
        #expect(results.count == 4)
        // BINARY order: uppercase (B=0x42, C=0x43) before lowercase (a=0x61, d=0x64).
        #expect(results[0]["label"] == .text("Banana"))
        #expect(results[1]["label"] == .text("Cherry"))
        #expect(results[2]["label"] == .text("apple"))
        #expect(results[3]["label"] == .text("date"))
    }

    /// InMemory ORDER BY on a TEXT column must use UTF-8 byte order — same as
    /// SQLite BINARY collation. `TypedValueComparator.compare` compares with
    /// `utf8.lexicographicallyPrecedes`, so every InMemory ordering surface follows
    /// the same byte-order rule.
    ///
    /// Fixture: "Banana" / "Cherry" / "apple" / "date" — same as the SQLite test
    /// above, expected in byte order: B(0x42) < C(0x43) < a(0x61) < d(0x64).
    @Test func binaryCollation_textOrdering_inMemory() async throws {
        let storage = makeInMemory()
        let ds = storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "label", type: .text, nullable: false)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])

        let rows: [[String: TypedValue]] = [
            ["label": .text("apple")],
            ["label": .text("Banana")],
            ["label": .text("Cherry")],
            ["label": .text("date")],
        ]
        try await ds.appendRows(id: id, rows: rows)

        let results = try await ds.queryRows(
            id: id,
            predicate: nil,
            orderBy: [OrderClause(column: Column(table: "", name: "label"), direction: .ascending)],
            limit: nil,
            offset: nil,
            columns: nil
        )
        #expect(results.count == 4)
        // Byte order: uppercase (B=0x42, C=0x43) before lowercase (a=0x61, d=0x64).
        #expect(results[0]["label"] == .text("Banana"))
        #expect(results[1]["label"] == .text("Cherry"))
        #expect(results[2]["label"] == .text("apple"))
        #expect(results[3]["label"] == .text("date"))
    }

    /// Cross-backend TEXT ordering parity with non-ASCII fixture strings.
    ///
    /// Fixture: "Z" (0x5A) / "a" (0x61) / "É" (0xC3 0x89 in UTF-8).
    /// UTF-8 byte order: "Z" < "a" < "É".
    ///
    /// Both InMemory (via `TypedValueComparator.compare`) and SQLite (BINARY
    /// collation) must return rows in the same byte-lexicographic order.
    /// "É" is U+00C9, UTF-8: [0xC3, 0x89]; its first byte (0xC3 = 195) is
    /// above all ASCII chars, so it sorts after ASCII "Z" and "a" in byte order.
    ///
    /// Verifies the parity property that TypedValueComparator guarantees: byte-order
    /// text ordering matches SQLite BINARY.
    @Test func binaryCollation_textOrdering_parity_inMemoryVsSQLite() async throws {
        let inMemoryStorage = makeInMemory()
        let sqliteStorage   = try makeSQLite()
        let inMemoryDS = inMemoryStorage.datasetStore
        let sqliteDS   = sqliteStorage.datasetStore

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "label", type: .text, nullable: false)
        ])
        // Non-ASCII fixture strings:
        //   "Z" = 0x5A (ASCII uppercase)
        //   "a" = 0x61 (ASCII lowercase)
        //   "É" = U+00C9, UTF-8: [0xC3, 0x89] — two-byte multi-byte sequence
        // Byte order: "Z" (0x5A) < "a" (0x61) < "É" (0xC3...).
        let rows: [[String: TypedValue]] = [
            ["label": .text("É")],   // multi-byte, highest byte value — insert first
            ["label": .text("a")],   // ASCII lowercase
            ["label": .text("Z")],   // ASCII uppercase — lowest byte value
        ]

        let inMemoryID = UUID()
        let sqliteID   = UUID()
        try await inMemoryDS.createDataset(id: inMemoryID, schema: schema, indexes: [])
        try await sqliteDS.createDataset(id: sqliteID,     schema: schema, indexes: [])
        try await inMemoryDS.appendRows(id: inMemoryID, rows: rows)
        try await sqliteDS.appendRows(id: sqliteID,     rows: rows)

        let orderClause = [OrderClause(column: Column(table: "", name: "label"), direction: .ascending)]

        let inMemoryResults = try await inMemoryDS.queryRows(
            id: inMemoryID, predicate: nil, orderBy: orderClause,
            limit: nil, offset: nil, columns: nil
        )
        let sqliteResults = try await sqliteDS.queryRows(
            id: sqliteID, predicate: nil, orderBy: orderClause,
            limit: nil, offset: nil, columns: nil
        )

        #expect(inMemoryResults.count == 3)
        #expect(sqliteResults.count == 3)

        // Both backends must agree on the order.
        #expect(inMemoryResults[0]["label"] == sqliteResults[0]["label"],
            "InMemory/SQLite first-rank mismatch — collation parity broken")
        #expect(inMemoryResults[1]["label"] == sqliteResults[1]["label"],
            "InMemory/SQLite second-rank mismatch — collation parity broken")
        #expect(inMemoryResults[2]["label"] == sqliteResults[2]["label"],
            "InMemory/SQLite third-rank mismatch — collation parity broken")

        // And the order must be byte order: "Z" < "a" < "É".
        #expect(inMemoryResults[0]["label"] == .text("Z"))
        #expect(inMemoryResults[1]["label"] == .text("a"))
        #expect(inMemoryResults[2]["label"] == .text("É"))
    }

    /// Equality predicate (.eq) uses byte-exact comparison (BINARY collation parity),
    /// NOT Unicode canonical equality.
    ///
    /// Fixture: insert NFC "É" (U+00C9, UTF-8: [0xC3, 0x89]); query with NFD
    /// "E\u{0301}" (UTF-8: [0x45, 0xCC, 0x81]). These are canonically equal under
    /// Unicode normalisation (Swift String == returns true) but byte-inequal — so
    /// both InMemory and SQLite must return 0 rows.
    ///
    /// PredicateEvaluator's .eq compares text by byte order, as SQLite BINARY does, so
    /// the InMemory backend returns 0 rows, matching SQLite.
    @Test func binaryCollation_equality_NFCvsNFD_inMemoryAndSQLite() async throws {
        let nfcE    = "\u{00C9}"       // precomposed É — 2 UTF-8 bytes: 0xC3 0x89
        let nfdE    = "E\u{0301}"      // decomposed E + combining accent — 3 bytes: 0x45 0xCC 0x81

        // Sanity: Swift String == considers them equal (canonical NFC), confirming
        // why TypedValue == was wrong for byte-exact collation.
        #expect(nfcE == nfdE, "precondition: Swift String == canonicalises NFC/NFD as equal")
        // Byte sequences must differ so the predicate test is meaningful.
        let nfcBytes = Array(nfcE.utf8)
        let nfdBytes = Array(nfdE.utf8)
        #expect(nfcBytes != nfdBytes, "precondition: UTF-8 bytes must differ for this test to be valid")

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "label", type: .text, nullable: false)
        ])

        // ── InMemory ──────────────────────────────────────────────────────────
        let inMemoryDS = makeInMemory().datasetStore
        let inMemoryID = UUID()
        try await inMemoryDS.createDataset(id: inMemoryID, schema: schema, indexes: [])
        try await inMemoryDS.appendRows(id: inMemoryID, rows: [["label": .text(nfcE)]])

        let inMemoryResults = try await inMemoryDS.queryRows(
            id: inMemoryID,
            predicate: .eq(Column(table: "", name: "label"), .text(nfdE)),
            orderBy: [], limit: nil, offset: nil, columns: nil
        )
        #expect(
            inMemoryResults.count == 0,
            "InMemory .eq must use byte-exact comparison: NFC É ≠ NFD E+combining"
        )

        // ── SQLite ────────────────────────────────────────────────────────────
        let sqliteDS = try makeSQLite().datasetStore
        let sqliteID = UUID()
        try await sqliteDS.createDataset(id: sqliteID, schema: schema, indexes: [])
        try await sqliteDS.appendRows(id: sqliteID, rows: [["label": .text(nfcE)]])

        let sqliteResults = try await sqliteDS.queryRows(
            id: sqliteID,
            predicate: .eq(Column(table: "", name: "label"), .text(nfdE)),
            orderBy: [], limit: nil, offset: nil, columns: nil
        )
        #expect(
            sqliteResults.count == 0,
            "SQLite BINARY .eq must return 0 rows: NFC É ≠ NFD E+combining under BINARY collation"
        )

        // ── Cross-backend agreement ───────────────────────────────────────────
        #expect(
            inMemoryResults.count == sqliteResults.count,
            "InMemory and SQLite must agree on equality result (BINARY parity)"
        )
    }
}
