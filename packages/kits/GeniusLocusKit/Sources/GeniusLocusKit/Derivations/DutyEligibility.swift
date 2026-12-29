import Foundation

public enum DutyEligibility: String, Codable, Sendable {
    case runnable, deferredToProvider, waitingResource, disabled, unavailable
}
