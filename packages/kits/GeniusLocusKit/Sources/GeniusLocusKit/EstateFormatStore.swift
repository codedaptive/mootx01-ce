import Foundation
import PersistenceKit

public actor EstateFormatStore {
    public static let schemaDeclaration = SchemaDeclaration(
        kitID: "GLKEstateFormat",
        version: 1,
        tables: [
            TableDeclaration(
                name: "glk_estate_format",
                columns: [
                    .text("id", nullable: false),
                    .int("major", nullable: false),
                    .int("minor", nullable: false),
                    .timestamp("updated_at", nullable: false),
                ],
                primaryKey: ["id"]
            )
        ]
    )

    private static let singletonID = "estate-format"
    private let storage: any Storage

    public init(storage: any Storage) {
        self.storage = storage
    }

    private static func declaration(atLedger ledger: Int) -> SchemaDeclaration {
        SchemaDeclaration(kitID: schemaDeclaration.kitID, version: ledger, tables: schemaDeclaration.tables)
    }

    public func readIfPresent() async throws -> EstateFormatVersion? {
        let registered: Int
        do { registered = try await storage.currentSchemaVersion(for: "GLKEstateFormat") }
        catch { throw EstateFormatError.storage(reason: String(describing: error)) }
        do {
            let schema = Self.declaration(atLedger: registered)
            try await storage.openExisting(schema: schema)
        } catch {
            if registered == 0 { return nil }
            if case let StorageError.storageLayoutRequiresMigration(stored, required) = error {
                throw EstateFormatError.migrationRequired(
                    current: .current, cause: .storageLayout(stored: stored, required: required))
            }
            throw EstateFormatError.storage(reason: String(describing: error))
        }
        let rows: [StorageRow]
        do { rows = try await storage.rowStore.query(
            table: "glk_estate_format",
            where: .eq(
                Column(table: "glk_estate_format", name: "id"),
                .text(Self.singletonID)
            ),
            orderBy: [], limit: 1, offset: nil)
        } catch {
            if registered == 0 { return nil }
            throw EstateFormatError.storage(reason: String(describing: error))
        }
        guard let row = rows.first else {
            if registered == 0 { return nil }
            throw EstateFormatError.storage(reason: "registered singleton row is missing")
        }
        guard
            case let .int(major)? = row["major"],
            case let .int(minor)? = row["minor"]
        else { throw EstateFormatError.storage(reason: "singleton row is malformed") }
        guard let major = UInt32(exactly: major) else {
            throw EstateFormatError.storage(reason: "estate-format major out of range")
        }
        guard let minor = UInt32(exactly: minor) else {
            throw EstateFormatError.storage(reason: "estate-format minor out of range")
        }
        return EstateFormatVersion(major: Int(major), minor: Int(minor))
    }

    public func stamp(_ version: EstateFormatVersion, now: Date) async throws {
        try await storage.open(schema: Self.schemaDeclaration)
        _ = try await storage.rowStore.upsert(
            table: "glk_estate_format",
            values: [
                "id": .text(Self.singletonID),
                "major": .int(Int64(version.major)),
                "minor": .int(Int64(version.minor)),
                "updated_at": .timestamp(now),
            ],
            conflictColumns: ["id"]
        )
    }

    public func requireCurrent() async throws {
        guard let found = try await readIfPresent() else {
            throw EstateFormatError.migrationRequired(current: .current, cause: .unstamped)
        }
        if found < .current {
            throw EstateFormatError.migrationRequired(
                current: .current, cause: .formatStamp(stored: found, required: .current))
        }
        if found > .current {
            throw EstateFormatError.unsupported(found: found, current: .current)
        }
    }
}
