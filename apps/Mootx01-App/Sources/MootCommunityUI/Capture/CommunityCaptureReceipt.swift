import Foundation

public struct CommunityCaptureReceipt: Sendable, Equatable {
    public let recordID: UUID
    public let effectivePolicy: CommunityCapturePolicy

    public init(recordID: UUID, effectivePolicy: CommunityCapturePolicy) {
        self.recordID = recordID
        self.effectivePolicy = effectivePolicy
    }
}
