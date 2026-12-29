// PostgreSQLTestDatabaseError.swift

/// Errors from the test-database helper.
public enum PostgreSQLTestDatabaseError: Error {
    /// The base URL could not be rewritten. `reason` names the problem; the
    /// URL itself is never carried, because it holds the password and the
    /// error text reaches test logs.
    case invalidURL(reason: String)
    /// A live test ran in a run that requires PostgreSQL
    /// (POSTGRES_TEST_REQUIRED exactly 1) with POSTGRES_TEST_URL unset or
    /// empty. The failure itself is recorded as an issue before this is thrown.
    case requiredButUnset
}
