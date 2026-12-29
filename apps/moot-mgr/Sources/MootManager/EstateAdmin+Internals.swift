// EstateAdmin+Internals.swift
//
// EstateAdmin's internal seams, which tests reach through `@testable import`.

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory

extension EstateAdmin {
    // MARK: - Internals

    /// Whether a hosted estate's backing storage is running the hot cache —
    /// i.e. its `rowStore` is a `CachingRowStore`. Returns nil for an unknown
    /// UUID. Internal so tests can inspect the hosted storage's cache tier
    /// through `@testable import`.
    func backingStorageIsCaching(for uuid: String) -> Bool? {
        guard let prov = hosted[uuid] else { return nil }
        if let sqlite = prov.storage as? SQLiteStorage {
            return sqlite.rowStore is CachingRowStore
        }
        if let mem = prov.storage as? InMemoryStorage {
            return mem.rowStore is CachingRowStore
        }
        return false
    }

    /// The backing storage retained for a hosted estate, or nil for an unknown UUID.
    /// Internal so tests can read the same storage the engine passes to the kit.
    func backingStorage(for uuid: String) -> (any Storage)? {
        hosted[uuid]?.storage
    }

    /// The kit and handle for a hosted estate, or nil for an unknown UUID.
    /// Internal so tests can write through the kit and verify the retained storage.
    func hostedEstate(for uuid: String) -> (kit: GeniusLocusKit, handle: EstateHandle)? {
        guard let prov = hosted[uuid] else { return nil }
        return (kit, prov.handle)
    }

    /// Record a hosted row without opening an estate, for payload, route and cache
    /// tests; the twin of Rust's `host_row_for_test` in `rust/src/estate_admin/test_seams.rs`.
    /// The kit has no mount state for this handle, so `payload()` reports "mounted";
    /// quiesce and drain fail in GeniusLocusKit. Swift tests mint the handle because
    /// `EstateHandle`'s initializer is internal to GeniusLocusKit. Production never
    /// calls this internal seam.
    func hostRowForTest(
        handle: EstateHandle,
        storage: any Storage,
        kind: EstateKind,
        backend: EstateBackendKind
    ) -> String {
        let key = handle.estateUUID.uuidString
        hosted[key] = Provenance(handle: handle, storage: storage, backend: backend, kind: kind)
        return key
    }

    /// The cache configuration this engine applies to every estate it
    /// provisions. Internal so tests can assert the resolved default is enabled
    /// with the expected ceiling.
    var resolvedCacheConfig: EstateCacheConfig { cacheConfig }
}
