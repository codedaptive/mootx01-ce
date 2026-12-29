// PostgreSQLTestDatabase.swift
//
// One throwaway PostgreSQL database per live test.
//
// On PostgreSQL one database is one estate (ruling R-10): every open of a
// database reaches the same fixed estate schema, whatever estate ID the
// configuration carries. Two tests sharing a database therefore share their
// tables, so each live test gets a database of its own, named
// `moot_test_<pid>_<16 hex>`, created before the test. Cleanup is queued on
// one process-wide background dropper, with up to 32 concurrent DROPs so
// they can share forced checkpoints. A later first-use sweep queues a best-effort
// drop for databases whose pid is confirmed dead; it leaves live pids, this
// process and names without a pid alone.
//
// The base URL comes from POSTGRES_TEST_URL. Only the database name in its
// path is replaced: user, password, host, port and the query string (for
// example `sslmode=disable`) are kept, so the helper works on a trust cluster
// and on a scram-sha-256 one alike. CREATE and DROP run on an admin
// connection to the base URL's own database, parsed by the pool's own
// `parseConnectionString` so TLS policy matches what the storage uses.
//
// Whether a live test runs is one rule (R-259 item 4, S-168), the same as
// LocusKit's: a non-empty POSTGRES_TEST_URL runs it; with the URL unset or
// empty, POSTGRES_TEST_REQUIRED exactly "1" fails it, and any other value
// (absent, empty, "true", "11") cancels it as a recorded skip. It never passes
// without running. `requiredSwitchDecision` is the rule;
// `.freshPostgreSQLDatabase` applies it to every case it carries.
//
// A library product for test targets only (ruling R-26): PersistenceKit's
// own PostgreSQL tests and any other package's live PostgreSQL tests reach the
// throwaway database through it instead of declaring the driver themselves.
// It links Swift Testing, so a production target must never depend on it.

import PersistenceKitPostgreSQL
import Darwin
import Foundation
import Logging
import PersistenceKit
@preconcurrency import PostgresNIO
import Testing

public enum PostgreSQLTestDatabase {

    /// The server the live tests run against, or nil when POSTGRES_TEST_URL
    /// is unset or empty. Whether a live test without it fails or skips is
    /// `decision`'s answer, not this property's.
    public static var baseURL: String? {
        baseURL(in: ProcessInfo.processInfo.environment)
    }

    /// `POSTGRES_TEST_URL` from `environment`; an unset or empty variable is
    /// nil, so an exported-but-empty variable counts as no server rather
    /// than handing the live tests an empty URL.
    public static func baseURL(in environment: [String: String]) -> String? {
        guard let url = environment["POSTGRES_TEST_URL"], !url.isEmpty else { return nil }
        return url
    }

    /// What a live PostgreSQL test does in this run (R-259 item 4, S-168).
    public enum RequiredSwitchDecision: Equatable, Sendable {
        /// Run against the server this base URL names.
        case run(String)
        /// Fail: no URL, and the run requires PostgreSQL.
        case fail
        /// Cancel with a recorded skip: no URL, and the run does not require PostgreSQL.
        case skip
    }

    /// The failure text of a live test in a run that requires PostgreSQL but
    /// names no server. It names both variables.
    public static let requiredButUnsetMessage: Comment =
        "POSTGRES_TEST_URL is unset or empty while POSTGRES_TEST_REQUIRED is exactly 1: a required PostgreSQL run must provide a live database"

    /// The skip text of a live test in a run that names no server and does
    /// not require one.
    public static let skippedMessage: Comment =
        "live PostgreSQL test not run: POSTGRES_TEST_URL is unset or empty and POSTGRES_TEST_REQUIRED is not 1"

    /// The rule, as a pure function of the two variables' values. A non-empty
    /// `url` runs whatever `required` says. Without one, only the exact text
    /// "1" fails; every other value (nil, empty, "0", "true", " 1", "11")
    /// skips. The same rule and vectors as LocusKit's live upgrade case.
    public static func requiredSwitchDecision(url: String?, required: String?) -> RequiredSwitchDecision {
        if let url, !url.isEmpty { return .run(url) }
        return required == "1" ? .fail : .skip
    }

    /// The rule applied to POSTGRES_TEST_URL and POSTGRES_TEST_REQUIRED as
    /// `environment` holds them.
    public static func decision(in environment: [String: String]) -> RequiredSwitchDecision {
        requiredSwitchDecision(url: environment["POSTGRES_TEST_URL"],
                               required: environment["POSTGRES_TEST_REQUIRED"])
    }

    /// The rule applied to this process's environment.
    public static var decision: RequiredSwitchDecision {
        decision(in: ProcessInfo.processInfo.environment)
    }

    /// False only when `decision` is `.skip`. For an `.enabled(if:)` trait on a
    /// live test: the runner then reports a skip when the live tests are off,
    /// and still starts the case when the run requires PostgreSQL, so the
    /// case's `.freshPostgreSQLDatabase` trait (or its own `decision` call)
    /// records the failure. Never use it as the only gate: on its own it lets
    /// a required run with no URL reach the body.
    public static var liveTestsNotSkipped: Bool {
        decision != .skip
    }

    /// The URL of the database the `.freshPostgreSQLDatabase` trait created
    /// for the running test case.
    @TaskLocal public static var scopedURL: String?
}
