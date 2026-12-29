import Foundation
import LocusKit
import PersistenceKit

/// Stage-specific filing failures preserve ARIA's existing response contract
/// while keeping the create/append/capture rollback inside the GLK boundary.
public enum DatasetFilingError: Error, LocalizedError {
    case storageUnavailable(String)
    case createFailed(String)
    case appendFailed(String)
    case handleFailed(String)

    /// Foundation callers receive the same filing detail as error interpolation.
    public var errorDescription: String? { description }
}
