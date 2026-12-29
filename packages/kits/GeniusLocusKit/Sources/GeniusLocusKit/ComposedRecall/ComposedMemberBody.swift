/// One returned member body.
public struct ComposedMemberBody: Sendable, Equatable, Codable {
    /// The drawer's storage id.
    public let id: String
    /// The drawer's verbatim content.
    public let content: String

    /// Memberwise initializer.
    public init(id: String, content: String) {
        self.id = id
        self.content = content
    }
}
