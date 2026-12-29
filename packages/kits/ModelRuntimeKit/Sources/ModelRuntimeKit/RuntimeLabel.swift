import Foundation

public struct RuntimeLabel: Sendable, Equatable {
    public let id: String; public let text: String
    /// Stores the label as given. `classify(request:session:)` requires label IDs to be
    /// unique within one request.
    public init(id: String, text: String) { self.id = id; self.text = text }
}
