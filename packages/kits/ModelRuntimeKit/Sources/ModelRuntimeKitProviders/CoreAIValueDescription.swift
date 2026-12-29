public struct CoreAIValueDescription: Sendable, Equatable {
    public var shape: [Int]
    public var scalar: CoreAIScalar

    public init(shape: [Int], scalar: CoreAIScalar) {
        self.shape = shape
        self.scalar = scalar
    }
}
