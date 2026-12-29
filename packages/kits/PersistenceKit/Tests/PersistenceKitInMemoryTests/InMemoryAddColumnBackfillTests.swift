import Foundation
import Testing
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

@Suite("InMemory addColumn backfills existing rows (K-421)")
struct InMemoryAddColumnBackfillTests {

    private static let kitID = "AddColumnBackfillInMemory"
    private static let table = "items"

    private static func items(_ columns: [ColumnDeclaration] = []) -> TableDeclaration {
        TableDeclaration(
            name: table,
            columns: [.uuid("id"), .text("name")] + columns,
            primaryKey: ["id"]
        )
    }

    private static func v2Schema(added: [ColumnDeclaration]) -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: kitID,
            version: 2,
            tables: [items(added)],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: added.map {
                SchemaOperation.addColumn(table: table, column: $0)
            })]
        )
    }

    private func openV1(
        extra: [ColumnDeclaration] = [],
        rows: [[String: TypedValue]] = [["name": .text("a")], ["name": .text("b")]]
    ) async throws -> (storage: InMemoryStorage, ids: [UUID]) {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: Self.kitID, version: 1, tables: [Self.items(extra)]
        ))
        var ids: [UUID] = []
        for values in rows {
            let id = UUID()
            var full = values
            full["id"] = .uuid(id)
            _ = try await storage.rowStore.insert(table: Self.table, values: full)
            ids.append(id)
        }
        return (storage, ids)
    }

    private func row(_ storage: InMemoryStorage, _ id: UUID) async throws -> StorageRow? {
        try await storage.rowStore.query(
            table: Self.table,
            where: .eq(Column(table: Self.table, name: "id"), .uuid(id)),
            orderBy: [], limit: 1, offset: nil
        ).first
    }

    private func survivingRow(_ storage: InMemoryStorage, _ id: UUID) async throws -> StorageRow {
        let found = try await row(storage, id)
        return try #require(found, "row \(id) must survive the migration")
    }

    private func migrationError(
        _ storage: InMemoryStorage, to schema: SchemaDeclaration
    ) async -> (any Error)? {
        do {
            try await storage.runAdmittedLadder(schema)
            return nil
        } catch {
            return error
        }
    }

    private func expectRefusedHop(
        _ storage: InMemoryStorage,
        ids: [UUID],
        column: String,
        schema: SchemaDeclaration
    ) async throws {
        for attempt in 1...2 {
            let thrown = try #require(
                await migrationError(storage, to: schema),
                "attempt \(attempt): migrate must refuse NOT NULL column \(column) with no usable default on a populated table"
            )
            let failure = try #require(thrown as? StorageError, "migrate must throw a StorageError, got \(thrown)")
            guard case .migrationFailed(let version, let reason) = failure else {
                Issue.record("migrate must throw migrationFailed, got \(failure)")
                return
            }
            #expect(version == 2, "the refused hop is the 1 to 2 hop")
            #expect(reason.contains(Self.table), "the reason names the table (\(reason))")
            #expect(reason.contains(column), "the reason names the column (\(reason))")
            #expect(reason.contains("NOT NULL"), "the reason says NOT NULL (\(reason))")
            #expect(reason.contains("no default"), "the reason says no default (\(reason))")
            #expect(try await storage.currentSchemaVersion(for: Self.kitID) == 1,
                    "the kit schema version stays at the last committed hop")
            #expect(try await storage.currentSchemaVersion() == 1,
                    "the global schema version stays at the last committed hop")
            for id in ids {
                let stored = try await survivingRow(storage, id)
                #expect(stored[column] == nil, "row \(id) must not carry the refused column \(column)")
            }
        }
    }


    @Test("NOT NULL int with a default backfills every existing row")
    func addColumnNotNullIntDefaultBackfillsOldRows() async throws {
        let (storage, ids) = try await openV1()
        let score = ColumnDeclaration(name: "score", type: .int, defaultValue: .int(7))
        try await storage.runAdmittedLadder(Self.v2Schema(added: [score]))
        for id in ids {
            let stored = try await survivingRow(storage, id)
            #expect(stored["score"] == .int(7), "row \(id) reads the default the hop wrote")
        }
        #expect(try await storage.currentSchemaVersion(for: Self.kitID) == 2)
        #expect(try await storage.currentSchemaVersion() == 2)
        await storage.close()
    }

    @Test("one hop adds NOT NULL columns of every renderable kind, and each old row reads the defaults")
    func addColumnNotNullDefaultsBackfillEachKind() async throws {
        let ref = try #require(UUID(uuidString: "4B1D2F3A-0421-4C5E-8F60-000000000421"))
        let clock = HLC(physicalTime: 1_700_000_000_000, logicalCount: 4, nodeID: 21)
        let added = [
            ColumnDeclaration(name: "label", type: .text, defaultValue: .text("x")),
            ColumnDeclaration(name: "flag", type: .bool, defaultValue: .bool(true)),
            ColumnDeclaration(name: "weight", type: .float, defaultValue: .float(0.5)),
            ColumnDeclaration(name: "mask", type: .bitmap, defaultValue: .bitmap(5)),
            ColumnDeclaration(name: "ref", type: .uuid, defaultValue: .uuid(ref)),
            ColumnDeclaration(name: "clock", type: .hlc, defaultValue: .hlc(clock)),
        ]
        let (storage, ids) = try await openV1()
        try await storage.runAdmittedLadder(Self.v2Schema(added: added))
        for id in ids {
            let stored = try await survivingRow(storage, id)
            #expect(stored["label"] == .text("x"), "row \(id): label reads its text default")
            #expect(stored["flag"] == .bool(true), "row \(id): flag reads its bool default")
            #expect(stored["weight"] == .float(0.5), "row \(id): weight reads its float default")
            #expect(stored["mask"] == .bitmap(5), "row \(id): mask reads its bitmap default")
            #expect(stored["ref"] == .uuid(ref), "row \(id): ref reads its uuid default")
            #expect(stored["clock"] == .hlc(clock), "row \(id): clock reads its hlc default")
        }
        #expect(try await storage.currentSchemaVersion(for: Self.kitID) == 2)
        #expect(try await storage.currentSchemaVersion() == 2)
        await storage.close()
    }


    @Test("NOT NULL int with no default refuses the hop on a populated table")
    func addColumnNotNullWithoutDefaultFailsOnPopulatedTable() async throws {
        let (storage, ids) = try await openV1()
        let req = ColumnDeclaration(name: "req", type: .int)
        try await expectRefusedHop(storage, ids: ids, column: "req", schema: Self.v2Schema(added: [req]))
        await storage.close()
    }

    @Test("NOT NULL timestamp with a default refuses the hop on a populated table")
    func addColumnNotNullTimestampDefaultFailsOnPopulatedTable() async throws {
        let (storage, ids) = try await openV1()
        let at = ColumnDeclaration(
            name: "at", type: .timestamp,
            defaultValue: .timestamp(Date(timeIntervalSince1970: 1_700_000_000))
        )
        try await expectRefusedHop(storage, ids: ids, column: "at", schema: Self.v2Schema(added: [at]))
        await storage.close()
    }


    @Test("nullable columns, with or without a default, leave every old row with no key")
    func addColumnNullableWithDefaultLeavesOldRowsNull() async throws {
        let (storage, ids) = try await openV1()
        let opt = ColumnDeclaration(name: "opt", type: .int, nullable: true, defaultValue: .int(9))
        let bits = ColumnDeclaration.bitmap("bits", nullable: true)
        try await storage.runAdmittedLadder(Self.v2Schema(added: [opt, bits]))
        for id in ids {
            let stored = try await survivingRow(storage, id)
            #expect(stored["opt"] == nil, "row \(id): the nullable int reads NULL, not its default 9")
            #expect(stored["bits"] == nil, "row \(id): the nullable bitmap reads NULL, not its default 0")
        }
        #expect(try await storage.currentSchemaVersion(for: Self.kitID) == 2)
        #expect(try await storage.currentSchemaVersion() == 2)
        await storage.close()
    }

    @Test("a nullable text column with no default leaves every old row with no key")
    func addColumnNullableWithoutDefaultLeavesOldRowsNull() async throws {
        let (storage, ids) = try await openV1()
        try await storage.runAdmittedLadder(Self.v2Schema(added: [.text("note", nullable: true)]))
        for id in ids {
            let stored = try await survivingRow(storage, id)
            #expect(stored["note"] == nil, "row \(id): the nullable text reads NULL")
        }
        #expect(try await storage.currentSchemaVersion(for: Self.kitID) == 2)
        #expect(try await storage.currentSchemaVersion() == 2)
        await storage.close()
    }

    @Test("NOT NULL int with no default succeeds on an empty table")
    func addColumnNotNullWithoutDefaultSucceedsOnEmptyTable() async throws {
        let (storage, _) = try await openV1(rows: [])
        let req = ColumnDeclaration(name: "req", type: .int)
        try await storage.runAdmittedLadder(Self.v2Schema(added: [req]))
        #expect(try await storage.currentSchemaVersion(for: Self.kitID) == 2,
                "the hop commits, so the schema version is 2")
        #expect(try await storage.currentSchemaVersion() == 2)
        await storage.close()
    }

    @Test("a column the declaration already has is skipped and its rows are untouched")
    func addColumnPresentColumnLeavesRowsUntouched() async throws {
        let (storage, ids) = try await openV1(
            extra: [ColumnDeclaration(name: "score", type: .int)],
            rows: [["name": .text("a"), "score": .int(3)]]
        )
        let score = ColumnDeclaration(name: "score", type: .int, defaultValue: .int(7))
        try await storage.runAdmittedLadder(Self.v2Schema(added: [score]))
        for id in ids {
            let stored = try await survivingRow(storage, id)
            #expect(stored["score"] == .int(3), "row \(id) keeps its own score, not the hop's default 7")
        }
        #expect(try await storage.currentSchemaVersion(for: Self.kitID) == 2)
        #expect(try await storage.currentSchemaVersion() == 2)
        await storage.close()
    }
}
