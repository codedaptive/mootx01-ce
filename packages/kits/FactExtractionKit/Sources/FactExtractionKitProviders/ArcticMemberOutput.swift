public struct ArcticMemberOutput: Decodable, Sendable, Equatable {
    public let name: String
    public let width: Int
    public let heads: [ArcticMemberOutputHead]

    public init(name: String, width: Int, heads: [ArcticMemberOutputHead]) {
        self.name = name
        self.width = width
        self.heads = heads
    }
}
