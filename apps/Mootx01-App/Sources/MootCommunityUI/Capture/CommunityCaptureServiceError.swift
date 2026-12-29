import Foundation

public enum CommunityCaptureServiceError: Error, Sendable, Equatable {
    case unavailable
    case malformedResponse
}
