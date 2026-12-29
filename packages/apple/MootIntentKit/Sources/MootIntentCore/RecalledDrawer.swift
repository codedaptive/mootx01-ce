/// One admissible structured row returned by the recall family.
///
/// Carries no platform framework conformance. A host layer that needs a
/// platform-specific entity type projects this value into it.
public struct RecalledDrawer: Sendable, Equatable, Identifiable {
    public let id: String
    /// The drawer's subject, the one text every admissible search row carries
    /// (ARIA_MCP_SPEC § 8.3 base row). Redacted rows carry the server's marker.
    public let subject: String?
    /// The row's excerpt: the best content span the rerank picked on a search
    /// row (ARIA v2 `excerpt`), when the row carries one.
    public let bestSpan: String?
    /// The room, when the row carries the drawer's placement (memory-get depth
    /// `full`); search rows carry none.
    public let room: String?
    /// The body. Present only on the memory-get depths that return it; a search
    /// row never carries it (spec § 8 invariants), so a consumer that wants the
    /// body hydrates by id.
    public let content: String?

    public init(id: String, subject: String? = nil, bestSpan: String? = nil,
                room: String? = nil, content: String? = nil) {
        self.id = id
        self.subject = subject
        self.bestSpan = bestSpan
        self.room = room
        self.content = content
    }

    /// The most complete text the row itself carries: the body when the surface
    /// returned one, else the best span, else the subject. Never composed from
    /// anything the row did not say; empty only for a row with no text at all.
    public var excerpt: String { content ?? bestSpan ?? subject ?? "" }
}
