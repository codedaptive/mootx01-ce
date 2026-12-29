import Foundation

public struct DerivationPreparation: Sendable {
    public let disposition: DerivationDisposition
    public let reason: String?
    public let prepared: PreparedDerivationAcceptance?
    public init(disposition: DerivationDisposition, reason: String? = nil,
                prepared: PreparedDerivationAcceptance? = nil) {
        self.disposition = disposition; self.reason = reason; self.prepared = prepared
    }
}
