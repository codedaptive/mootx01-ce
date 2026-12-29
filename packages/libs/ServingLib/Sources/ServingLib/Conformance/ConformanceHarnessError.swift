public enum ConformanceHarnessError: Error, Equatable, Sendable, CustomStringConvertible {
    case invalidCaseFile(file: String, reason: String)
    case noCases

    public var description: String {
        switch self {
        case .invalidCaseFile(let file, let reason):
            return "invalid case file \(file): \(reason)"
        case .noCases:
            return "the folder holds no case"
        }
    }
}
