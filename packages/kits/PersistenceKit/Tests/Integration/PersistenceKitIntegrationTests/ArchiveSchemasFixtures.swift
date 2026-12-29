@testable import PersistenceKitSchemaMigrations
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import Testing

extension PostgreSQLArchiveSchemasTests {
    static let oldFormSimple = "pk_0123456789abcdef0123456789abcdef"
    static let oldFormHyphenated = "pk_01234567-89AB-CDEF-0123-456789ABCDEF"

    static let accepted = [
        "pk_0123456789abcdef0123456789ABCDEF",
        "pk_01234567-89ab-cdef-0123-456789ABCDEF",
    ]

    static let rejected = [
        "pk_foo",
        "pk_0123456789abcdef0123456789abcde",
        "pk_0123456789abcdef0123456789abcdef0",
        "PK_0123456789abcdef0123456789abcdef",
        "moot",
        "moot_archive",
        "pk_01234567-89ab-cdef-0123-456789abcdeg",
    ]

    static let manifestColumns = [
        "archived_name text NO",
        "relkind text NO",
        "source_name text NO",
        "source_schema text NO",
    ]


    static let archiveSchema = PostgreSQLStorage.archiveSchemaName
    static let manifestTable = PostgreSQLStorage.archiveManifestTableName

    typealias Read = (String) async throws -> [String]

    func makeStorage(_ url: String) -> PostgreSQLStorage {
        PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 1)))
    }

    func archive(_ url: String) async throws -> [ArchivedRelation] {
        let storage = makeStorage(url)
        let moved: [ArchivedRelation]
        do {
            moved = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission()).archivedRelations
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
        return moved
    }

    func lit(_ text: String) -> String { SQLQuoting.stringLiteral(text) }

    func ident(_ name: String) -> String { SQLQuoting.identifier(name) }

    func inArchive(_ name: String) -> String {
        "\(ident(Self.archiveSchema)).\(ident(name))"
    }

    func run(_ read: Read, _ statements: String...) async throws {
        for statement in statements { _ = try await read(statement) }
    }
}
