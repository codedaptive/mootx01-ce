import PersistenceKit

/// Both estate registries use this non-boxing identity check. A value-type Storage
/// has no stable instance identity and cannot participate in either registry.
func corpusStorageInstance(_ storage: any Storage) throws -> any Storage & AnyObject {
    guard type(of: storage) is AnyClass,
          let instance = storage as? (any Storage & AnyObject) else {
        throw CorpusKitError.invalidConfiguration("CorpusKit requires a class-instance Storage for shared estate state")
    }
    return instance
}
