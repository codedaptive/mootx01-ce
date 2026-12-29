import AriaMCPWire
import Foundation

// MARK: - S6 Tabular Data

/// A typed S6 tabular column definition.
public struct S6Column: Sendable, Equatable {
    public let name: String
    /// "text" | "int" | "float" | "bool"
    public let type: String

    public init(name: String, type: String) {
        self.name = name; self.type = type
    }
}
