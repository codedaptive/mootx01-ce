public struct RowGroupCount: Sendable, Equatable {
    public let key: String?
    public let count: Int

    public init(key: String?, count: Int) {
        self.key = key
        self.count = count
    }
}
