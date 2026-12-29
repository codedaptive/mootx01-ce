// GeniusLocusKit+openStorage.swift — the storage of an estate open on this kit.

import Foundation
import LocusKit
import PersistenceKit

extension GeniusLocusKit {
    /// The storage of a handle in the registry. A handle not in the registry
    /// (closed, never opened on this kit, or mid-close: `close` drops the
    /// registry entry first and the storage last) throws
    /// `GeniusLocusKitError.estateNotOpen`; so does a registered handle with
    /// no retained storage, which only tests build.
    package func openStorage(_ handle: EstateHandle) throws -> any Storage {
        _ = try estate(for: handle)
        // Production never builds a registered handle without storage: `open`
        // sets the registry entry and the storage together, with no await
        // between, and `close` drops the storage after the registry entry.
        // Only tests remove the storage from a registered handle (for
        // example FactVectorLifecycleTests+RegistryHolders.swift,
        // RebuildDerivedAcceleratorsParityTests+BareEstate.swift); this then
        // throws `estateNotOpen`.
        guard let storage = storages[handle] else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        return storage
    }
}
