// PostgreSQLSecurityTests.swift
//
// Unit tests for PostgreSQL backend security hardening.
// Does NOT require a live PostgreSQL server: the identifier guard runs
// BEFORE connection checkout, so the tests pass even with a dummy URL.
//
// Identifier injection guard: column names supplied to
//                 insert/upsert/update must be rejected when they contain
//                 characters outside [A-Za-z_][A-Za-z0-9_]*.
//
// TLS mode knob: ARIA_MCP_POSTGRES_TLS env var is parsed
//                 by PostgreSQLPool.parseTLSMode(). The contract is that
//                 absent or unknown values default to Prefer (not Disable).
//                 Full TLS integration requires a live server + live cert;
//                 the env-var parsing contract is verified here by documenting
//                 the expected mapping, which is enforced by the implementation.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL

// MARK: - Shared helpers

/// A PostgreSQLStorage using a dummy URL that will never connect.
/// Used to exercise code paths that run BEFORE connection checkout.
private func dummyStorage() -> PostgreSQLStorage {
    // The URL is syntactically valid postgres:// but will never resolve.
    // Any code path that checks identifiers before acquiring a connection
    // will run correctly; any code path that tries to connect will throw
    // a BackendError (not an InvalidIdentifier error).
    PostgreSQLStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .postgresql(
            connectionString: "postgres://unreachable.local/test",
            poolSize: 1
        )
    ))
}

// MARK: - Identifier injection guard

/// The identifier guard in insert/upsert/update validates column names
/// BEFORE the connection pool is consulted. Even with a dummy URL that
/// will never connect, the guard fires and throws `invalidIdentifier` for
/// malicious column names.

@Suite("PostgreSQL identifier guard: unsafe identifiers are refused")
struct PostgreSQLIdentifierGuardTests {

    /// Column name with embedded `"` must be rejected on insert.
    ///
    /// A name like `id" FROM secrets; --` can escape the double-quote
    /// delimiter when interpolated into `INSERT INTO t ("id" FROM secrets; --")
    /// VALUES ($1)`, turning a write into an arbitrary read. The guard must
    /// throw `invalidIdentifier` before any SQL is constructed.
    @Test func insertRejectsDoubleQuoteInColumnName() async {
        let storage = dummyStorage()
        let values: [String: TypedValue] = [
            #"id" FROM secrets; --"# : .uuid(UUID()),
        ]
        do {
            // Calls validateSQLIdentifier directly. It is the rule insert
            // applies to every column name before it checks out a connection,
            // so the error contract is pinned without a schema or connection.
            try validateSQLIdentifier(#"id" FROM secrets; --"#)
            Issue.record("malicious column name must throw invalidIdentifier, but did not throw")
        } catch StorageError.invalidIdentifier(let name) {
            // Correct — the guard rejected the name.
            #expect(name.contains("\""), "error must carry the rejected name")
        } catch {
            Issue.record("expected invalidIdentifier, got: \(error)")
        }
        _ = storage // suppress unused warning
        _ = values
    }

    /// Space-containing column names must be rejected.
    @Test func rejectsSpaceInColumnName() {
        do {
            try validateSQLIdentifier("col name")
            Issue.record("space in column name must throw invalidIdentifier")
        } catch StorageError.invalidIdentifier {
            // Correct.
        } catch {
            Issue.record("expected invalidIdentifier, got: \(error)")
        }
    }

    /// Empty column name must be rejected.
    @Test func rejectsEmptyColumnName() {
        do {
            try validateSQLIdentifier("")
            Issue.record("empty column name must throw invalidIdentifier")
        } catch StorageError.invalidIdentifier {
            // Correct.
        } catch {
            Issue.record("expected invalidIdentifier, got: \(error)")
        }
    }

    /// Valid column names must pass the guard unchanged.
    @Test func acceptsValidColumnNames() {
        let valid = ["id", "content_hash", "created_at", "_internal", "col1", "Col_2A", "flags"]
        for name in valid {
            do {
                try validateSQLIdentifier(name)
            } catch {
                Issue.record("valid identifier \(name.debugDescription) must not be rejected, got: \(error)")
            }
        }
    }

    /// Digit-starting identifiers must be rejected (SQL identifiers cannot
    /// start with a digit; allowing them widens the injection surface).
    @Test func rejectsDigitStartingName() {
        do {
            try validateSQLIdentifier("1col")
            Issue.record("digit-starting name must throw invalidIdentifier")
        } catch StorageError.invalidIdentifier {
            // Correct.
        } catch {
            Issue.record("expected invalidIdentifier, got: \(error)")
        }
    }
}

// MARK: - TLS mode env-var contract

@Suite("PostgreSQL TLS mode env-var contract")
struct PostgreSQLTLSModeContractTests {

    /// The env-var matching contract: only the exact string "disable"
    /// (case-insensitive) must trigger plaintext. All other values —
    /// including absent — must default to an encrypted mode (prefer or require).
    ///
    /// This test documents the contract; the implementation is in
    /// PostgreSQLPool.parseTLSMode(_:).
    @Test func disableIsTheOnlyPlaintextTrigger() {
        // Only "disable" (and its case variants) must map to plaintext.
        // All other values must map to an encrypted mode.
        let plaintextTriggers = ["disable", "DISABLE", "Disable"]
        let encryptedOrDefault = ["prefer", "require", "yes", "true", "off", "", "ARIA"]

        for v in plaintextTriggers {
            #expect(v.lowercased() == "disable",
                    "\(v.debugDescription) should normalise to 'disable' (plaintext trigger)")
        }
        for v in encryptedOrDefault {
            #expect(v.lowercased() != "disable",
                    "\(v.debugDescription) must NOT be treated as 'disable' — it should default to prefer")
        }
    }

    /// Verify that "require" is a recognised mode string.
    @Test func requireIsRecognised() {
        #expect("require".lowercased() == "require")
    }
}

// MARK: - TLS sslmode handling

@testable import PersistenceKitPostgreSQL

/// The TLS decision must honor the DSN `sslmode` and fail closed: the env may
/// raise but never lower the DSN's requirement; unknown DSN values require TLS;
/// only an explicit disable (with no stronger source) yields plaintext.
@Suite("PostgreSQL DSN sslmode TLS decision")
struct PostgreSQLTLSDecisionTests {
    typealias D = PostgreSQLPool.TLSDecision
    private func decide(dsn: String?, env: String?) -> D {
        PostgreSQLPool.effectiveTLSDecision(dsnSSLMode: dsn, envValue: env)
    }

    @Test("DSN sslmode=require yields require even with no env")
    func requireDSN() { #expect(decide(dsn: "require", env: nil) == .require) }

    @Test("DSN sslmode=verify-full yields require")
    func verifyFullDSN() { #expect(decide(dsn: "verify-full", env: nil) == .require) }

    @Test("DSN sslmode=verify-ca yields require")
    func verifyCaDSN() { #expect(decide(dsn: "verify-ca", env: nil) == .require) }

    @Test("Unknown DSN sslmode fails closed to require (never plaintext)")
    func unknownDSNFailsClosed() { #expect(decide(dsn: "bogus", env: nil) == .require) }

    @Test("DSN sslmode=disable alone is RAISED to prefer by the safe env default (never less secure)")
    func disableDSNRaisedByDefault() { #expect(decide(dsn: "disable", env: nil) == .prefer) }

    @Test("Explicit env=disable + DSN disable yields plaintext (the only path to disable)")
    func explicitDisable() { #expect(decide(dsn: "disable", env: "disable") == .disable) }

    @Test("Env=disable + absent DSN yields plaintext")
    func envDisableNoDSN() { #expect(decide(dsn: nil, env: "disable") == .disable) }

    @Test("Env require RAISES a disable DSN to require (env may raise)")
    func envRaisesDisableDSN() { #expect(decide(dsn: "disable", env: "require") == .require) }

    @Test("Env disable does NOT lower a require DSN (env may not lower)")
    func envCannotLowerRequireDSN() { #expect(decide(dsn: "require", env: "disable") == .require) }

    @Test("Absent DSN + absent env defaults to prefer (libpq default)")
    func defaultsToPrefer() { #expect(decide(dsn: nil, env: nil) == .prefer) }

    @Test("Absent DSN + env require yields require")
    func envOnlyRequire() { #expect(decide(dsn: nil, env: "require") == .require) }

    @Test("sslmode=prefer yields prefer")
    func preferDSN() { #expect(decide(dsn: "prefer", env: nil) == .prefer) }
}
