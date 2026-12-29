public struct ArcticMemberOutputHead: Decodable, Sendable, Equatable {
    public let name: String
    public let width: Int
    public let columns: [Int]

    enum CodingKeys: String, CodingKey { case name, width, columns }

    public init(name: String, width: Int, columns: [Int]) {
        self.name = name
        self.width = width
        self.columns = columns
    }

    public init(from decoder: Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        name = try values.decode(String.self, forKey: .name)
        width = try values.decode(Int.self, forKey: .width)
        var pair = try values.nestedUnkeyedContainer(forKey: .columns)
        columns = [try pair.decode(Int.self), try pair.decode(Int.self)]
        guard pair.isAtEnd else {
            throw DecodingError.dataCorruptedError(in: pair, debugDescription: "columns is not a [start, end] pair")
        }
    }
}
