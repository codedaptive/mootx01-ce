import PersistenceKitSchemaMigrations
import PersistenceKitSQLiteTestSupport
import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("Ladder holes and repair", .persistenceScratchDirectory)
struct LadderHoleTests {

    private func makeStorage(_ url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)
        ))
    }

    private func tempURL() -> URL {
        PersistenceScratchDirectory.url("estate.sqlite")
    }

    private static let things = TableDeclaration(
        name: "things", columns: [.text("id"), .text("name")], primaryKey: ["id"])

    private static func kit(version: Int, hops: [Migration]) -> SchemaDeclaration {
        SchemaDeclaration(kitID: "HoleKit", version: version, tables: [things], migrations: hops)
    }

    private static func addColumn(_ name: String) -> SchemaOperation {
        .addColumn(table: "things", column: .text(name, nullable: true))
    }

    @Test("a hole is a nonzero stored version inside the ladder's range with no hop")
    func holeDefinition() {
        let ladder = Self.kit(version: 20, hops: [
            Migration(fromVersion: 10, toVersion: 19, operations: [Self.addColumn("a")]),
            Migration(fromVersion: 19, toVersion: 20, operations: [Self.addColumn("b")]),
        ])
        #expect(!ladder.ladderHasHole(atStoredVersion: 0), "fresh is never a hole")
        #expect(!ladder.ladderHasHole(atStoredVersion: 10))
        #expect(!ladder.ladderHasHole(atStoredVersion: 19))
        #expect(!ladder.ladderHasHole(atStoredVersion: 20), "current is never a hole")
        #expect(!ladder.ladderHasHole(atStoredVersion: 21), "newer than declared is not a hole")
        for inside in 11...18 {
            #expect(ladder.ladderHasHole(atStoredVersion: inside), "\(inside) has no hop")
        }
        #expect(!ladder.ladderHasHole(atStoredVersion: 3), "below every hop is the base-CREATE convention")
        let bare = Self.kit(version: 4, hops: [])
        #expect(!bare.ladderHasHole(atStoredVersion: 2), "no ladder, no hole")
    }

    @Test("opening at a hole is refused and the ledger is left where it was")
    func holeRefused() async throws {
        let url = tempURL()
        do {
            let stamp = try makeStorage(url)
            try await stamp.open(schema: Self.kit(version: 12, hops: []))
            #expect(try await stamp.currentSchemaVersion(for: "HoleKit") == 12)
            await stamp.close()
        }
        let storage = try makeStorage(url)
        let ladder = Self.kit(version: 20, hops: [
            Migration(fromVersion: 10, toVersion: 19, operations: [Self.addColumn("a")]),
            Migration(fromVersion: 19, toVersion: 20, operations: [Self.addColumn("b")]),
        ])
        await #expect(throws: StorageError.self) {
            try await migrateSchema(of: storage, to: ladder, admission: mintSchemaUpgradeAdmission())
        }
        #expect(try await storage.currentSchemaVersion(for: "HoleKit") == 12)
        #expect(try rawStrings("SELECT name FROM pragma_table_info('things') WHERE name IN ('a', 'b')", at: url).isEmpty)
        await storage.close()
    }

    @Test("a stored version below every hop still opens by the base-CREATE convention")
    func belowLadderOpens() async throws {
        let url = tempURL()
        do {
            let stamp = try makeStorage(url)
            try await stamp.open(schema: Self.kit(version: 1, hops: []))
            await stamp.close()
        }
        let storage = try makeStorage(url)
        let ladder = Self.kit(version: 3, hops: [
            Migration(fromVersion: 2, toVersion: 3, operations: [Self.addColumn("late")]),
        ])
        try await migrateSchema(of: storage, to: ladder, admission: mintSchemaUpgradeAdmission())
        #expect(try await storage.currentSchemaVersion(for: "HoleKit") == 3)
        #expect(try rawStrings("SELECT name FROM pragma_table_info('things') WHERE name = 'late'", at: url) == ["late"])
        await storage.close()
    }

}
