import Foundation

public struct LocalExecutionReport: Codable, Sendable, Equatable {
    public let eligibility: DutyEligibility
    public let reason: String
    public let maximumSources: Int
    public var runnable: Bool { eligibility == .runnable }
}
