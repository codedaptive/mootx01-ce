extension ColumnType {
    package var isStoredAsText: Bool {
        switch self {
        case .text, .uuid, .timestamp: true
        default: false
        }
    }
}
