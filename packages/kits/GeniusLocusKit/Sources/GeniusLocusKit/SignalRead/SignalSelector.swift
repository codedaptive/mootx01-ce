import Foundation
import LocusKit

public struct SignalSelector: Codable, Sendable, Equatable {
    public let kind: SignalKind
    public let model: String
    public let scope: SignalScope

    public init(kind: SignalKind, model: String, scope: SignalScope = .estate) {
        self.kind = kind
        self.model = model
        self.scope = scope
    }
}
