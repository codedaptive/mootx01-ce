@testable import PersistenceKitSchemaMigrations
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import Testing

@Suite("PostgreSQL archive of estate-ID schemas")
struct PostgreSQLArchiveSchemasTests {
    @Test func archiveSchemaNameIsFixed() {
        #expect(PostgreSQLStorage.archiveSchemaName == "moot_archive")
    }



    @Test func isEstateIDSchemaNameAcceptsBothOldFormsInAnyHexCase() {
        for name in Self.accepted + [Self.oldFormSimple, Self.oldFormHyphenated] {
            #expect(isEstateIDSchemaName(name), "\(name) is an estate-ID schema name")
        }
    }

    @Test func isEstateIDSchemaNameRejectsEveryOtherName() {
        for name in Self.rejected {
            #expect(!isEstateIDSchemaName(name), "\(name) is not an estate-ID schema name")
        }
    }


    @Test(.freshPostgreSQLDatabase) func predicateAcceptsBothOldEstateIDForms() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await PostgreSQLTestDatabase.withStatements(in: url) { read in
            for schema in Self.accepted {
                try await createItems(read, schema: schema, labels: ["a"])
            }

            let got = try await archive(url)

            #expect(Set(got.map(\.sourceSchema)) == Set(Self.accepted), "exactly the accepted names are estate-ID schemas")
            for schema in Self.accepted {
                #expect(try await relationsIn(read, schema).isEmpty, "\(schema) is emptied")
                #expect(try await schemaExists(read, schema), "\(schema) still exists")
            }
        }
    }

    @Test(.freshPostgreSQLDatabase) func predicateLeavesEveryOtherSchemaNameAlone() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await PostgreSQLTestDatabase.withStatements(in: url) { read in
            #expect(Self.rejected[1].utf8.count - "pk_".utf8.count == 31, "the 31-digit vector")
            #expect(Self.rejected[2].utf8.count - "pk_".utf8.count == 33, "the 33-digit vector")
            for schema in Self.rejected where schema != "moot" {
                try await createItems(read, schema: schema, labels: ["kept"])
            }

            let got = try await archive(url)

            #expect(got.isEmpty, "no rejected name is moved: \(got)")
            for schema in Self.rejected where schema != "moot" {
                #expect(try await read("SELECT \"label\" FROM \(ident(schema)).\"items\"") == ["kept"],
                        "\(schema) keeps its table and row")
            }
            #expect(try await relationExists(read, Self.archiveSchema, Self.manifestTable) == false,
                    "no manifest is created when nothing matches")
        }
    }

    @Test(.freshPostgreSQLDatabase) func noEstateIDSchemaReturnsNothingAndCreatesNoArchive() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await PostgreSQLTestDatabase.withStatements(in: url) { read in
            try await run(read,
                "CREATE SCHEMA \"other_estate\"",
                "CREATE TABLE \"other_estate\".\"estate_rows\" (\"label\" TEXT PRIMARY KEY)",
                "INSERT INTO \"other_estate\".\"estate_rows\" VALUES ('estate')")

            let got = try await archive(url)

            #expect(got.isEmpty, "nothing to archive: \(got)")
            #expect(try await schemaExists(read, Self.archiveSchema) == false, "moot_archive is not created")
            #expect(try await read("SELECT \"label\" FROM \"other_estate\".\"estate_rows\"") == ["estate"])
        }
    }
}
