// PostgreSQLTestDatabase+Scope.swift

import PersistenceKitPostgreSQL
import Darwin
import Foundation
import Logging
import PersistenceKit
@preconcurrency import PostgresNIO
import Testing

extension PostgreSQLTestDatabase {
    /// Settles a live test that takes no `.freshPostgreSQLDatabase` trait:
    /// returns the base URL on `.run`, throws after recording the failure on
    /// `.fail`, and cancels the test with a recorded skip on `.skip`.
    public static func requireBaseURL(sourceLocation: SourceLocation = #_sourceLocation) throws -> String {
        switch decision {
        case .run(let base):
            return base
        case .fail:
            Issue.record(requiredButUnsetMessage, sourceLocation: sourceLocation)
            throw PostgreSQLTestDatabaseError.requiredButUnset
        case .skip:
            try Test.cancel(skippedMessage, sourceLocation: sourceLocation)
        }
    }

    /// The URL a live test opens its storage on. Inside a case carrying
    /// `.freshPostgreSQLDatabase` it is never nil: the trait fails or skips
    /// the case before its body runs when there is no server. Outside the
    /// trait it is nil and records an issue: with POSTGRES_TEST_URL set, the
    /// trait is missing; in a required run with no URL, the run cannot be
    /// proven. Either way a live test cannot pass without having run.
    public static var url: String? {
        guard baseURL != nil else {
            if decision == .fail { Issue.record(requiredButUnsetMessage) }
            return nil
        }
        guard let scopedURL else {
            Issue.record("a live PostgreSQL test must carry the .freshPostgreSQLDatabase trait")
            return nil
        }
        return scopedURL
    }
}
