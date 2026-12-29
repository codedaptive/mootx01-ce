public struct LoRATensorSpec: Sendable, Equatable {
    public let name: String
    public let shape: [Int]
    public let dtype: String

    init?(json: Any) {
        guard let entry = json as? [String: Any], let name = entry["name"] as? String,
              let shape = Self.nonNegativeIntegers(entry["shape"]), let dtype = entry["dtype"] as? String else { return nil }
        self.name = name; self.shape = shape; self.dtype = dtype
    }

    static func nonNegativeIntegers(_ json: Any?) -> [Int]? {
        guard let values = json as? [Any] else { return nil }
        let integers = values.compactMap { JSONIntegerLiteral.int64($0) }.filter { $0 >= 0 }.map { Int($0) }
        return integers.count == values.count ? integers : nil
    }
}
