import Foundation

extension GeniusLocusKit {
    func matrixRecords(for handle: EstateHandle) throws -> MatrixRecordStore {
        guard registry[handle] != nil, mountStates[handle] != .draining, let storage = storages[handle] else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        if let store = matrixRecordStores[handle] { return store }
        let store = MatrixRecordStore(storage: storage)
        matrixRecordStores[handle] = store
        return store
    }
}
