// FreshPostgreSQLDatabaseTrait.swift

import Testing

/// Gives each test case it is applied to a fresh database of its own and
/// queues its drop when the case ends, passed or failed, without awaiting
/// the background DROP. Read the URL with
/// `PostgreSQLTestDatabase.url`. With no POSTGRES_TEST_URL the case body
/// never runs: it fails when POSTGRES_TEST_REQUIRED is exactly 1, and is
/// cancelled with a recorded skip otherwise (`PostgreSQLTestDatabase.decision`).
public struct FreshPostgreSQLDatabaseTrait: TestTrait, TestScoping {
    /// The trait carries no state.
    public init() {}

    /// Settle the case by `PostgreSQLTestDatabase.decision`. On `.run`, create
    /// the case's database, run the case with its URL in
    /// `PostgreSQLTestDatabase.scopedURL`, and enqueue its background drop on
    /// every path without awaiting the DROP. On
    /// `.fail`, record the failure and skip the body. On `.skip`, cancel the
    /// case, which the runner reports as skipped.
    public func provideScope(
        for test: Test,
        testCase: Test.Case?,
        performing function: @Sendable () async throws -> Void
    ) async throws {
        // The test-level scope (no case) only wraps the cases; each case is
        // settled on its own below.
        guard testCase != nil else {
            try await function()
            return
        }
        let base: String
        switch PostgreSQLTestDatabase.decision {
        case .run(let url):
            base = url
        case .fail:
            Issue.record(PostgreSQLTestDatabase.requiredButUnsetMessage)
            return
        case .skip:
            try Test.cancel(PostgreSQLTestDatabase.skippedMessage)
        }
        let database = try await PostgreSQLTestDatabase.create(base: base)
        do {
            try await PostgreSQLTestDatabase.$scopedURL.withValue(database.url) {
                try await function()
            }
        } catch {
            await PostgreSQLTestDatabaseDropper.shared.enqueueDrop(name: database.name, base: base)
            throw error
        }
        await PostgreSQLTestDatabaseDropper.shared.enqueueDrop(name: database.name, base: base)
    }
}
