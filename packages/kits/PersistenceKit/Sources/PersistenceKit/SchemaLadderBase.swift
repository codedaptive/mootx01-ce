public struct SchemaLadderBase: Sendable {
    package let storage: any Storage

    package init(_ storage: any Storage) {
        self.storage = storage
    }
}
