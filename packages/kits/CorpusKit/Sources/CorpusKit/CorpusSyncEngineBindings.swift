import PersistenceKit
import Synchronization

/// Weak storage identities prevent pointer reuse and do not extend estate lifetimes.
/// The in-progress set permits initialized retry replay after public schema registration;
/// an unresolved durable intent remains refused independently of runtime membership.
enum CorpusSyncEngineBindings {
    private struct Entry {
        weak var storage: (any Storage & AnyObject)?
        var initialized: Set<CorpusSyncEngineKind> = []
        var enabling: Set<CorpusSyncEngineKind> = []
    }
    private static let entries = Mutex<[ObjectIdentifier: Entry]>([:])

    static func set(_ kind: CorpusSyncEngineKind, storage: any Storage,
                    initialized: Bool, enabling: Bool) throws {
        let instance = try corpusStorageInstance(storage)
        entries.withLock { entries in
            entries = entries.filter { $0.value.storage != nil }
            let key = ObjectIdentifier(instance)
            var entry = entries[key] ?? Entry(storage: instance)
            if initialized { entry.initialized.insert(kind) } else { entry.initialized.remove(kind) }
            if enabling { entry.enabling.insert(kind) } else { entry.enabling.remove(kind) }
            entries[key] = entry
        }
    }

    static func contains(_ kind: CorpusSyncEngineKind, storage: any Storage, duringInbound: Bool) throws -> Bool {
        let instance = try corpusStorageInstance(storage)
        return entries.withLock { entries in
            entries = entries.filter { $0.value.storage != nil }
            guard let entry = entries[ObjectIdentifier(instance)], entry.storage === instance else { return false }
            return entry.initialized.contains(kind) || (duringInbound && entry.enabling.contains(kind))
        }
    }
}
