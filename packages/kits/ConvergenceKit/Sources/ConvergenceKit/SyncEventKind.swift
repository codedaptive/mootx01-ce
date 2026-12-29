import PersistenceKit

/// Codable mirror of PersistenceKit.StorageEvent.
public enum SyncEventKind: String, Sendable, Codable {
    case insert
    case update
    case delete

    public init(from event: StorageEvent) {
        switch event {
        case .insert: self = .insert
        case .update: self = .update
        case .delete: self = .delete
        }
    }

    public var asStorageEvent: StorageEvent {
        switch self {
        case .insert: return .insert
        case .update: return .update
        case .delete: return .delete
        }
    }
}
