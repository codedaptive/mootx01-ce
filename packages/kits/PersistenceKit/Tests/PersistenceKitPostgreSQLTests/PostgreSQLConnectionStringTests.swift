// PostgreSQLConnectionStringTests.swift
//
// How `PostgreSQLPool.parseConnectionString` treats the credentials in a
// `postgres://` URL.
//
// - A URL the parser refuses raises `StorageError.invalidConfiguration` whose
//   reason, `invalid connection string: <reason>`, names the problem and never
//   the input (SPEC I-9a): the URL carries the password, and the error text
//   reaches logs. The refused vectors are the same three in both ports. No
//   server is needed; the parse fails before any connection is attempted.
// - User name and password are percent-decoded before they reach the server,
//   so a password holding `@`, `:` or `/` (which must be percent-encoded in
//   the URL) authenticates. Live on POSTGRES_TEST_URL (a recorded skip without
//   it, a failure when POSTGRES_TEST_REQUIRED is exactly 1); the cluster
//   `make pg-up` starts uses scram-sha-256, so a wrong password is refused.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport

/// The password every refused vector carries; it must not appear in the error.
private let refusedPassword = "s3cretPW"

/// A refused vector: a label that is safe to print, and the URL it names. The
/// URL carries `refusedPassword`, so it must never become a test argument or
/// appear in a failure message: Swift Testing prints every argument of a
/// parameterised test, and a failure message ends up in logs.
private struct RefusedURL {
    let label: String
    let url: String
}

/// URLs the parser refuses: a port that is not a number, a scheme that is not
/// postgres, and an unclosed IPv6 bracket. Each carries `refusedPassword`.
private let refusedURLTable = [
    RefusedURL(label: "non-numeric port",
               url: "postgres://moot_user:\(refusedPassword)@db.example:notaport/estate"),
    RefusedURL(label: "scheme that is not postgres",
               url: "mysql://moot_user:\(refusedPassword)@db.example/estate"),
    RefusedURL(label: "unclosed IPv6 bracket",
               url: "postgres://moot_user:\(refusedPassword)@[::1/estate"),
]

/// The labels of `refusedURLTable`: the only thing a test argument or a failure
/// message may print for a refused vector.
private let refusedLabels = refusedURLTable.map(\.label)

struct PostgreSQLConnectionStringTests {

    /// The open path (`PostgreSQLStorage.open` → pool → parse) refuses each
    /// vector with `StorageError.invalidConfiguration`, whose reason reads
    /// `invalid connection string: <reason>` (SPEC I-9a), and the
    /// error carries neither the URL nor its password. The test argument is
    /// the vector's label; the URL is looked up inside the test, and no
    /// message below prints the URL, the reason or the error text, because
    /// each of them would hold the credential exactly when the check fails.
    @Test(arguments: refusedLabels)
    func refusedURLErrorCarriesNoCredential(label: String) async {
        guard let vector = refusedURLTable.first(where: { $0.label == label }) else {
            Issue.record("no refused vector labelled \(label)")
            return
        }
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .postgresql(connectionString: vector.url, poolSize: 1)
        ))
        let schema = SchemaDeclaration(kitID: "ConnectionStringKit", version: 1, tables: [])
        do {
            try await storage.open(schema: schema)
            Issue.record("open accepted the \(label) URL the parser must refuse")
        } catch {
            let text = String(describing: error)
            guard case StorageError.invalidConfiguration(let reason) = error else {
                Issue.record("\(label): expected StorageError.invalidConfiguration, got \(type(of: error))")
                await storage.close()
                return
            }
            #expect(reason.hasPrefix("invalid connection string: "),
                    "\(label): reason lacks the 'invalid connection string: ' prefix")
            #expect(!text.contains(refusedPassword), "\(label): error text carries the password")
            #expect(!text.contains(vector.url), "\(label): error text carries the URL")
        }
        await storage.close()
    }

    /// A role whose password holds `@`, `:` and `/` opens an estate through a
    /// URL carrying that password percent-encoded. The role name carries a
    /// percent-encoded `-` too, so the user name is decoded as well.
    @Test(.freshPostgreSQLDatabase)
    func percentEncodedCredentialsAuthenticate() async throws {
        guard let cs = PostgreSQLTestDatabase.url else { return }
        let role = "moot-pw-" + String(format: "%08x", UInt32.random(in: .min ... .max))
        let password = "p@ss:w/rd"
        // Role and password are built here from fixed text and hex digits,
        // never from input; DDL cannot take bind parameters. One DO block, so
        // the role and its grant are one transaction: a failed grant leaves
        // no role behind on the cluster.
        _ = try await PostgreSQLTestDatabase.strings(
            """
            DO $$ BEGIN
              CREATE ROLE "\(role)" LOGIN PASSWORD '\(password)';
              EXECUTE format('GRANT CREATE ON DATABASE %I TO %I', current_database(), '\(role)');
            END $$
            """, in: cs)

        var components = try #require(URLComponents(string: cs))
        components.percentEncodedUser = role.replacingOccurrences(of: "-", with: "%2D")
        components.percentEncodedPassword = "p%40ss%3Aw%2Frd"
        let encoded = try #require(components.string)

        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .postgresql(connectionString: encoded, poolSize: 1)
        ))
        var opened: (any Error)?
        do {
            try await storage.open(schema: SchemaDeclaration(kitID: "ConnectionStringKit", version: 1, tables: []))
            #expect(try await storage.currentSchemaVersion() == 1)
        } catch {
            opened = error
        }
        await storage.close()
        // The role owns the estate schema the open created; drop what it owns
        // in this database before the role itself.
        _ = try await PostgreSQLTestDatabase.strings("DROP OWNED BY \"\(role)\"", in: cs)
        _ = try await PostgreSQLTestDatabase.strings("DROP ROLE \"\(role)\"", in: cs)
        if let opened { Issue.record("open with percent-encoded credentials failed: \(opened)") }
    }

    @Test
    func queryErrorCarriesNoCredential() async {
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .postgresql(connectionString: redactionConnectionString, poolSize: 1)
        ))
        do {
            _ = try await storage.tableExists("drawers-s3cretPW")
            Issue.record("tableExists accepted a name that is not an identifier")
        } catch {
            let described = String(describing: error)
            let reflected = String(reflecting: error)
            let redacted = (error as? StorageError) == .invalidIdentifier(name: "drawers-[REDACTED]")
            #expect(redacted, "the error is not the redacted invalidIdentifier")
            #expect(!described.contains("s3cretPW"), "String(describing:) carries the password")
            #expect(!reflected.contains("s3cretPW"), "String(reflecting:) carries the password")
            #expect(described.contains("[REDACTED]"), "String(describing:) lacks [REDACTED]")
            #expect(reflected.contains("[REDACTED]"), "String(reflecting:) lacks [REDACTED]")
        }
        await storage.close()
    }
}
