import PersistenceKitSchemaMigrations

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import PersistenceKitConformance

struct PostgreSQLConformanceTests {
    @Test(.freshPostgreSQLDatabase) func postgresLadderConformance() async throws {
        let estate = ResettingEstate(url: try #require(PostgreSQLTestDatabase.url))
        let runner = ConformanceRunner(backendName: "PostgreSQL", marker: { storage, change in
            guard let storage = storage as? PostgreSQLStorage else {
                Issue.record("Unexpected conformance backend")
                return
            }
            storage.backend.observerRegistry.deliver(.row(change))
        }, migrate: { storage, schema in
            let durable = try #require(storage as? PostgreSQLStorage)
            try await migrateSchema(of: durable, to: schema, admission: mintSchemaUpgradeAdmission())
        }) {
            try await estate.next()
        }
        do {
            try await runner.runAll()
        } catch {
            await estate.close()
            throw error
        }
        await estate.close()
    }
}

private actor ResettingEstate {
    static let reset = """
        DO $$ DECLARE s text; BEGIN \
        FOR s IN SELECT nspname FROM pg_namespace \
        WHERE nspname !~ '^pg_' AND nspname NOT IN ('public', 'information_schema') \
        LOOP EXECUTE format('DROP SCHEMA %I CASCADE', s); END LOOP; END $$
        """

    private let url: String
    private var current: PostgreSQLStorage?

    init(url: String) {
        self.url = url
    }

    func next() async throws -> PostgreSQLStorage {
        await close()
        _ = try await PostgreSQLTestDatabase.strings(Self.reset, in: url)
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 2)))
        current = storage
        return storage
    }

    func close() async {
        await current?.close()
        current = nil
    }
}
