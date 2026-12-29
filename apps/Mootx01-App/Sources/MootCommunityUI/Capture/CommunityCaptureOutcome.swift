import Foundation

public enum CommunityCaptureOutcome: Sendable, Equatable {
    case applied(CommunityCaptureReceipt)
    case refused(field: CommunityCaptureRefusedField, reason: String)
    case failed(reason: String)
}
