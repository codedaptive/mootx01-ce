public enum GroupKey: Sendable, Equatable {
    case column(String)
    case asciiLowercased(String)

    public var column: String {
        switch self {
        case .column(let name), .asciiLowercased(let name):
            return name
        }
    }
}
