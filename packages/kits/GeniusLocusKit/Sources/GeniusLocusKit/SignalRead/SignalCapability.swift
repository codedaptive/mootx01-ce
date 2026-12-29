import Foundation
import LocusKit

public struct SignalCapability: Codable, Sendable, Equatable {
    public let kind: SignalKind
    public let model: String
    public let resolvedModelID: String
    public let supportedScopes: [String]
    public let resultKind: String
    public let availability: String
    public let reason: String?

    public init(kind: SignalKind, model: String, resolvedModelID: String,
                supportedScopes: [String], resultKind: String,
                availability: String, reason: String? = nil) {
        self.kind = kind
        self.model = model
        self.resolvedModelID = resolvedModelID
        self.supportedScopes = supportedScopes
        self.resultKind = resultKind
        self.availability = availability
        self.reason = reason
    }
}
