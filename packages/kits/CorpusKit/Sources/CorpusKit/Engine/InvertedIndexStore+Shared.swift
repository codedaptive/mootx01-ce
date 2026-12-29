import PersistenceKit
import Synchronization

extension InvertedIndexStore {
    private struct WeakEntry {
        weak var store: InvertedIndexStore?
    }

    private static let registry = Mutex<[ObjectIdentifier: WeakEntry]>([:])

    static func shared(storage: any Storage) throws -> InvertedIndexStore {
        let instance = try corpusStorageInstance(storage)
        let key = ObjectIdentifier(instance)
        return registry.withLock { entries in
            entries = entries.filter { $0.value.store != nil }
            if let store = entries[key]?.store, (store.storage as AnyObject) === instance {
                return store
            }
            let store = InvertedIndexStore(storage: storage)
            entries[key] = WeakEntry(store: store)
            return store
        }
    }
}
