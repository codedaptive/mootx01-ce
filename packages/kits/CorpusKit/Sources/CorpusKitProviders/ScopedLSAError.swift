import Foundation

public enum ScopedLSAError: Error, Sendable {
    case invalidWingID
    case changedCohort
    case generationMismatch
}
