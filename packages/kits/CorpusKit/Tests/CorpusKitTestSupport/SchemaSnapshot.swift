package struct SchemaSnapshot: Equatable {
    package var versions: [String: Int] = [:]
    package var tables: Set<String> = []
}
