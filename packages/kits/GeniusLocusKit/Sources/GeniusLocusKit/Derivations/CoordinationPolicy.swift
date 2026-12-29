import Foundation

public struct CoordinationPolicy: Codable, Sendable {
    public let registrationMaxAgeMillis: Int64
    public let claimDurationMillis: Int64
    public let renewBeforeExpiryMillis: Int64
    public let futureSkewMillis: Int64
    public let revision: String
    public var isValid: Bool {
        (1...30 * 86_400_000).contains(registrationMaxAgeMillis)
        && (1...86_400_000).contains(claimDurationMillis)
        && (0...claimDurationMillis).contains(renewBeforeExpiryMillis)
        && (0...300_000).contains(futureSkewMillis) && !revision.isEmpty
    }
    public init(registrationMaxAgeMillis: Int64 = 86_400_000,
                claimDurationMillis: Int64 = 3_600_000,
                renewBeforeExpiryMillis: Int64 = 1_200_000,
                futureSkewMillis: Int64 = 300_000,
                revision: String = "preferred-worker-v1") {
        self.registrationMaxAgeMillis = registrationMaxAgeMillis
        self.claimDurationMillis = claimDurationMillis
        self.renewBeforeExpiryMillis = renewBeforeExpiryMillis
        self.futureSkewMillis = futureSkewMillis
        self.revision = revision
    }
}
