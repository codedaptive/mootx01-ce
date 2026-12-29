import Foundation

public enum ConformanceRequest: Sendable, Equatable {
    case json(JSONValue)
    case bytes(String)

    public func frame() throws -> Data {
        switch self {
        case .json(let value):
            return try value.encoded()
        case .bytes(let text):
            return Data(text.utf8)
        }
    }
}
