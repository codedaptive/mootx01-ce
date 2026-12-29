import PersistenceKit

extension VectorStore {

    func _consumeDeleteCredit(_ key: RowKey) -> Bool {
        guard let count = locallyDeletedKeys[key] else { return false }
        locallyDeletedKeys[key] = count == 1 ? nil : count - 1
        return true
    }
}
