import Foundation

public enum MatrixRecordError: Error, Sendable, Equatable {
    case corrupt(String)
    case workingSetLimit(String)
    case publicationConflict
    case sourceChanged
    case maintenanceUnavailable
}
