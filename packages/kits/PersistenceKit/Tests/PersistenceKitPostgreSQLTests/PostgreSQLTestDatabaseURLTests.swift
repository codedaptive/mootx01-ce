// PostgreSQLTestDatabaseURLTests.swift
//
// The URL rewrite of `PostgreSQLTestDatabase`, which lives in the
// PersistenceKitPostgreSQLTestSupport product, and its refusal of a base URL
// it cannot rewrite (`invalidURL(reason:)`, never the URL), and the run, fail
// or skip rule every live test follows (`requiredSwitchDecision`). Runs
// without a server.

import PersistenceKitPostgreSQLTestSupport
import Testing

@Suite("PostgreSQL test database URL")
struct PostgreSQLTestDatabaseURLTests {
    /// An empty POSTGRES_TEST_URL is unset: no server, as with no variable at
    /// all.
    @Test func anEmptyTestURLIsUnset() {
        #expect(PostgreSQLTestDatabase.baseURL(in: [:]) == nil)
        #expect(PostgreSQLTestDatabase.baseURL(in: ["POSTGRES_TEST_URL": ""]) == nil)
        #expect(PostgreSQLTestDatabase.baseURL(in: ["POSTGRES_TEST_URL": "postgres://h/db"]) == "postgres://h/db")
    }

    /// A non-empty URL runs whatever the required switch says; without one,
    /// only the exact text "1" fails and every other value (absent, empty,
    /// "true", padded, repeated) skips. Same vectors as LocusKit's
    /// `requiredSwitchDecisionVectors`.
    @Test func requiredSwitchDecisionVectors() {
        let url = "scratch-url"
        let offFlags: [String?] = [nil, "", "0", "true", "01", " 1", "1 ", "yes", "TRUE", "11"]
        var vectors: [(url: String?, required: String?,
                       expected: PostgreSQLTestDatabase.RequiredSwitchDecision)] = []
        for flag in offFlags + ["1"] {
            vectors.append((url, flag, .run(url)))
        }
        for missingURL: String? in [nil, ""] {
            vectors.append((missingURL, "1", .fail))
            for flag in offFlags {
                vectors.append((missingURL, flag, .skip))
            }
        }
        for vector in vectors {
            #expect(PostgreSQLTestDatabase.requiredSwitchDecision(url: vector.url, required: vector.required)
                    == vector.expected,
                    "url: \(String(describing: vector.url)) required: \(String(describing: vector.required))")
        }
    }

    /// `decision(in:)` reads POSTGRES_TEST_URL and POSTGRES_TEST_REQUIRED from
    /// the given environment and applies the same rule: an empty URL counts as
    /// unset, and "true" is not the required switch.
    @Test func decisionReadsTheEnvironment() {
        #expect(PostgreSQLTestDatabase.decision(in: [:]) == .skip)
        #expect(PostgreSQLTestDatabase.decision(in: ["POSTGRES_TEST_REQUIRED": "1"]) == .fail)
        #expect(PostgreSQLTestDatabase.decision(in: ["POSTGRES_TEST_URL": "", "POSTGRES_TEST_REQUIRED": "1"]) == .fail)
        #expect(PostgreSQLTestDatabase.decision(in: ["POSTGRES_TEST_URL": "u", "POSTGRES_TEST_REQUIRED": "1"]) == .run("u"))
        #expect(PostgreSQLTestDatabase.decision(in: ["POSTGRES_TEST_REQUIRED": "true"]) == .skip)
    }

    /// Only the database name changes: credentials (percent-encoded), host,
    /// port and the query string survive, so a scram-sha-256 cluster URL
    /// works as well as a trust one.
    @Test func replacingTheDatabaseKeepsEverythingElse() throws {
        #expect(try PostgreSQLTestDatabase.replacingDatabase(
            in: "postgres://moot_test:p%40ss@localhost:55432/moot_test?sslmode=disable", with: "moot_test_00ff")
            == "postgres://moot_test:p%40ss@localhost:55432/moot_test_00ff?sslmode=disable")
        #expect(try PostgreSQLTestDatabase.replacingDatabase(
            in: "postgresql://postgres@127.0.0.1:55441", with: "moot_test_01")
            == "postgresql://postgres@127.0.0.1:55441/moot_test_01")
    }

    /// A base URL the rewrite cannot parse is refused with a reason only: the
    /// URL carries the password, and the error text reaches test logs.
    @Test func aRefusedURLErrorCarriesNoCredential() {
        let url = "postgres://moot_test:s3cretPW@[::1/moot_test"
        do {
            _ = try PostgreSQLTestDatabase.replacingDatabase(in: url, with: "moot_test_00ff")
            Issue.record("replacingDatabase accepted a URL it must refuse")
        } catch {
            let text = String(describing: error)
            #expect(!text.contains("s3cretPW"), "error text: \(text)")
            #expect(!text.contains(url), "error text: \(text)")
        }
    }
}
