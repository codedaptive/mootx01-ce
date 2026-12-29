import Foundation
import Testing
@testable import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

// DerivationObserverFailureTests support: views over the reported DerivationSyncFailure list
// (authorizer errors, retraction-lookup failures, abandoned retractions).

extension Array where Element == DerivationSyncFailure {
    /// Authorizer errors as (table, rowKey, event), in report order.
    var authorizerErrors: [(table: String, rowKey: UUID?, event: StorageEvent)] {
        compactMap { failure -> (table: String, rowKey: UUID?, event: StorageEvent)? in
            guard case .authorizerError(let table, let rowKey, let event, _) = failure else { return nil }
            return (table, rowKey, event)
        }
    }

    /// Retraction-lookup failures as (table, sourceID, attempt), in report order.
    var retractionLookupFailures: [(table: String, sourceID: String, attempt: Int)] {
        compactMap { failure -> (table: String, sourceID: String, attempt: Int)? in
            guard case .retractionLookupFailed(let table, let sourceID, let attempt, _) = failure else { return nil }
            return (table, sourceID, attempt)
        }
    }

    /// Abandoned retractions as (table, sourceID, attempts), in report order.
    var retractionAbandonments: [(table: String, sourceID: String, attempts: Int)] {
        compactMap { failure -> (table: String, sourceID: String, attempts: Int)? in
            guard case .retractionAbandoned(let table, let sourceID, let attempts) = failure else { return nil }
            return (table, sourceID, attempts)
        }
    }
}
