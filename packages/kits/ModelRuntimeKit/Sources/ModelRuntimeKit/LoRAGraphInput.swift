public struct LoRAGraphInput: Sendable, Equatable {
    public let name: String
    public let shape: [Int]
    public let isFloat16: Bool

    public init(name: String, shape: [Int], isFloat16: Bool) {
        self.name = name
        self.shape = shape
        self.isFloat16 = isFloat16
    }
}
