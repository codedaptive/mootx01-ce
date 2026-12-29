import Foundation

public enum FactSourceScope: Codable, Equatable, Sendable {
    case estate
    case sourceIDs([String])

    var allowedIDs: Set<String>? {
        switch self {
        case .estate: nil
        case .sourceIDs(let ids): Set(ids)
        }
    }
}
