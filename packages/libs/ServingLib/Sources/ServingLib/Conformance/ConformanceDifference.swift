public struct ConformanceDifference: Sendable, Equatable {
    public let file: String
    public let name: String
    public let expected: String
    public let actual: String

    public init(file: String, name: String, expected: String, actual: String) {
        self.file = file
        self.name = name
        self.expected = expected
        self.actual = actual
    }
}
