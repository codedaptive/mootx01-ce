// KitIDValidationTests.swift
//
// The kit ID rule (S-115) on the in-memory backend. A kit ID must be non-empty
// printable ASCII, bytes 0x21 through 0x7E inclusive. Registration (open,
// openExisting, migrate) and both inputs of renameSchemaKit refuse any other ID
// with StorageError.constraintViolation, before the ledger, a table, a row or a
// declaration changes. The SQL identifier walk runs first (I-21).
//
// Each registration case gives every route a declaration it would accept if the ID
// were valid. This isolates kit-ID validation from version and completeness
// mismatches, which also report constraintViolation.
//
// What a refusal must leave unchanged: each kit's ledger reading, whether the
// database holds no tables, each table's existence and complete typed row values,
// and the probe/drawers notifications. A sentinel proves each observed feed is live.
// InMemory keeps declarations in table state and has no physical catalog to read,
// so its physical fact is "n/a".

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

@Suite(.timeLimit(.minutes(1)))
struct InMemoryKitIDValidationTests {

    /// Refused IDs shared byte for byte with Rust. Embedded, leading and trailing
    /// spaces are distinct refusal cases; neither end of an ID is trimmed.
    private static let invalidKitIDs = [
        "", "cafe\u{0301}", "caf\u{00e9}", "has space", "\u{0000}", "\u{001f}", "\u{007f}", "\u{03bb}", "\u{1f680}",
        " PlainKit", "PlainKit ",
    ]

    /// Kit IDs the rule accepts: an ordinary ID, both inclusive boundaries, the
    /// punctuation set, and every printable byte in one ID.
    private static let validKitIDs = [
        "PlainKit", "!", "~", "!kit:.-_/~'\"[]",
        String(decoding: Array(UInt8(0x21)...UInt8(0x7E)), as: UTF8.self),
    ]

    /// The kits the populated estate holds.
    private static let populatedKits = ["OldKit", "Bystander", "NewKit"]

    /// The kits a rename case reads: the populated ones plus two that never exist.
    static let renameKits = ["OldKit", "Bystander", "NewKit", "FreshNew", "NoSuchKit"]

    /// The tables the registration cases read.
    private static let refusedTables = ["drawers", "kit_id_refused_probe"]

    /// `drawers` in the base layout.
    private static let drawersBase = TableDeclaration(
        name: "drawers", columns: [.uuid("id"), .text("name")], primaryKey: ["id"])

    /// The table the refused registrations would create: declared wide, with a note column.
    private static let refusedWide = TableDeclaration(
        name: "kit_id_refused_probe", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])

    /// The same table declared narrow. A registration that left the wide layout behind would differ from this.
    private static let refusedNarrow = TableDeclaration(
        name: "kit_id_refused_probe", columns: [.uuid("id")], primaryKey: ["id"])

    /// The probe that closes each registration case: a valid kit declaring the narrow layout.
    private static func probeLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: "ProbeKit", version: 1, tables: [refusedNarrow])
    }

    /// `kitID` at version 1 with the base `drawers` layout.
    private static func baseLayout(_ kitID: String) -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 1, tables: [drawersBase])
    }

    /// A one-table declaration whose table name is unique to `index`.
    private static func validTable(_ index: Int) -> TableDeclaration {
        TableDeclaration(name: "kit_id_probe_\(index)", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])
    }

    /// The registration routes into the in-memory backend. Each takes a declaration and must refuse an invalid kit ID.
    private enum Route: CaseIterable {
        case opening, openingExisting, migrating

        /// Runs the route with `schema`.
        func run(_ storage: any Storage, _ schema: SchemaDeclaration) async throws {
            switch self {
            case .opening: try await storage.open(schema: schema)
            case .openingExisting: try await storage.openExisting(schema: schema)
            case .migrating: try await storage.migrate(to: schema)
            }
        }
    }

    /// The declaration each route would accept for `kitID` if the ID were valid. openExisting takes version 0
    /// with no tables, the ledger reading of an unknown ID, so nothing can be missing or mismatched. The other
    /// routes declare `kit_id_refused_probe` at version 1.
    private static func acceptable(_ route: Route, kitID: String) -> SchemaDeclaration {
        switch route {
        case .openingExisting:
            return SchemaDeclaration(kitID: kitID, version: 0, tables: [])
        case .opening, .migrating:
            return SchemaDeclaration(kitID: kitID, version: 1, tables: [refusedWide])
        }
    }

    /// The populated estate: `OldKit` at version 1 declares `drawers`, which holds one row;
    /// `Bystander` (7) and `NewKit` (2) hold ledger rows and no tables.
    private func populate(_ storage: any Storage) async throws {
        try await storage.open(schema: Self.baseLayout("OldKit"))
        _ = try await storage.rowStore.insert(table: "drawers", values: [
            "id": .uuid(UUID()), "name": .text("base drawer"),
        ])
        try await storage.open(schema: SchemaDeclaration(kitID: "Bystander", version: 7, tables: []))
        try await storage.open(schema: SchemaDeclaration(kitID: "NewKit", version: 2, tables: []))
    }

    // MARK: - Registration on a fresh estate

    /// On a fresh estate every route refuses every invalid kit ID with constraintViolation and leaves the
    /// facts as they were. Each route is given a declaration it would accept for a valid ID. The routes run
    /// in turn on one store, so a refusal that wrote anything would show before the next route runs.
    @Test func inMemoryKitIDRegistrationRejectsInvalidWithoutMutation() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let stream = storage.observer.observe(table: "kit_id_refused_probe", events: [.insert, .update, .delete])

        for kitID in Self.invalidKitIDs {
            for route in Route.allCases {
                let label = "\(route) with kit ID \(kitID.debugDescription)"
                let before = await snapshot(storage, kits: [kitID], tables: Self.refusedTables)
                await Self.expectConstraintViolation(label) {
                    try await route.run(storage, Self.acceptable(route, kitID: kitID))
                }
                let after = await snapshot(storage, kits: [kitID], tables: Self.refusedTables)
                let diff = Self.changes(before, after)
                #expect(diff.isEmpty, "\(label) changed state: \(diff)")
            }
        }

        try await storage.migrate(to: Self.probeLayout())
        try await expectSentinelFirst(storage, stream)
    }

    // MARK: - Registration on a populated estate

    /// On a populated estate every route refuses every invalid kit ID with constraintViolation and leaves the
    /// ledger rows, every `drawers` row's typed values, and the probe table as they were.
    @Test func inMemoryKitIDPopulatedRegistrationRefusalPreservesState() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await populate(storage)
        let stream = storage.observer.observe(table: "kit_id_refused_probe", events: [.insert, .update, .delete])

        for kitID in Self.invalidKitIDs {
            let kits = Self.populatedKits + [kitID]
            for route in Route.allCases {
                let label = "\(route) with kit ID \(kitID.debugDescription)"
                let before = await snapshot(storage, kits: kits, tables: Self.refusedTables)
                await Self.expectConstraintViolation(label) {
                    try await route.run(storage, Self.acceptable(route, kitID: kitID))
                }
                let after = await snapshot(storage, kits: kits, tables: Self.refusedTables)
                let diff = Self.changes(before, after)
                #expect(diff.isEmpty, "\(label) changed state: \(diff)")
            }
        }

        try await storage.migrate(to: Self.probeLayout())
        try await expectSentinelFirst(storage, stream)
    }

    // MARK: - Rename

    /// Both inputs of renameSchemaKit are refused for every invalid kit ID, on a fresh estate and on a
    /// populated one. Each refused pair leaves the ledger and the table unchanged. A refusal must not come
    /// out as noRow or conflict, which is what an unchecked ID would give. Each phase subscribes
    /// before its refusals and ends with a known sentinel, which must be the feed's first change.
    @Test func inMemoryKitIDRenameRejectsInvalidWithoutMutation() async throws {
        let fresh = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let freshStream = fresh.observer.observe(table: "drawers", events: [.insert, .update, .delete])
        for kitID in Self.invalidKitIDs {
            await expectRenamesRefused(fresh, pairs: [(kitID, "NewKit"), ("OldKit", kitID), (kitID, kitID)])
        }
        // Only after every fresh-state refusal, create the table for the feed's live sentinel.
        try await fresh.open(schema: Self.baseLayout("OldKit"))
        try await expectSentinelFirst(fresh, freshStream, table: "drawers", extraValues: ["name": .text("fresh sentinel")])

        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await populate(storage)
        let stream = storage.observer.observe(table: "drawers", events: [.insert, .update, .delete])
        for kitID in Self.invalidKitIDs {
            await expectRenamesRefused(storage, pairs: [
                (kitID, "FreshNew"), ("OldKit", kitID), (kitID, kitID), (kitID, "NewKit"), ("NoSuchKit", kitID),
            ])
        }
        try await expectSentinelFirst(storage, stream, table: "drawers", extraValues: ["name": .text("populated sentinel")])
    }

    // MARK: - SQL identifier order

    /// For every route, an invalid kit ID with an invalid table name (or migration name) is reported by that
    /// name, as the SQL walk runs before the kit ID check.
    @Test func inMemoryKitIDSQLIdentifierFailurePrecedesInvalidID() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        for kitID in Self.invalidKitIDs {
            let tableFailure = SchemaDeclaration(kitID: kitID, version: 1, tables: [
                TableDeclaration(name: "a\"b", columns: [.text("id")], primaryKey: ["id"]),
            ])
            let migrationFailure = SchemaDeclaration(kitID: kitID, version: 2, tables: [], migrations: [
                Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: "a b")]),
            ])
            for route in Route.allCases {
                let label = "\(route) with kit ID \(kitID.debugDescription)"
                await Self.expectInvalidIdentifier("\(label), table a\"b", named: "a\"b") {
                    try await route.run(storage, tableFailure)
                }
                await Self.expectInvalidIdentifier("\(label), migration a b", named: "a b") {
                    try await route.run(storage, migrationFailure)
                }
            }
        }
    }

    // MARK: - Valid IDs

    /// Every valid kit ID registers through open, openExisting and migrate, reads its version, and takes part in
    /// a rename: a renamed row keeps its version, a move back restores it, an absent old ID reads noRow, and a
    /// present target reads conflict.
    @Test func inMemoryKitIDPrintableASCIIRegistrationAndRename() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(kitID: "Bystander", version: 7, tables: []))

        for (index, kitID) in Self.validKitIDs.enumerated() {
            let schema = SchemaDeclaration(kitID: kitID, version: 1, tables: [Self.validTable(index)])
            try await storage.open(schema: schema)
            try await storage.openExisting(schema: schema)
            try await storage.migrate(to: schema)
            #expect(try await storage.schemaLedgerVersion(for: kitID) == .version(1),
                    "\(kitID.debugDescription) must read version 1")

            let moved = "moved_\(index)"
            #expect(try await storage.renameSchemaKit(from: kitID, to: moved) == .renamed(version: 1))
            #expect(try await storage.currentSchemaVersion(for: kitID) == 0)
            #expect(try await storage.renameSchemaKit(from: moved, to: kitID) == .renamed(version: 1))
            #expect(try await storage.schemaLedgerVersion(for: kitID) == .version(1))
            #expect(try await storage.renameSchemaKit(from: "NoSuchKit_\(index)", to: kitID) == .noRow)
            #expect(try await storage.renameSchemaKit(from: "Bystander", to: kitID)
                    == .conflict(oldVersion: 7, newVersion: 1))
        }
    }
}
