// VectorStore+SharedRegistry.swift
//
// One VectorStore per storage instance.
//
// A VectorStore keeps per-instance in-memory state over its storage: the
// generation caches, the open-publish flip guard (the open-flip counter and
// epoch behind `_registryReadIsCommitted`), and the binary, float and HNSW
// indexes. A second store over the same storage cannot see the first one's
// open flip, so it could cache a serving generation that has not committed.
// `VectorStore.shared(for:sidecarURL:)` therefore hands every caller with the
// same storage instance the same store.
//
// Identity, not equality: the key is `ObjectIdentifier` of the storage
// object. The lookup takes `any Storage & AnyObject` because only a class
// instance has a stable identity; a value-type storage would be boxed afresh
// on every call.
//
// Lifetime: the registry holds the store weakly. It keeps neither the store
// nor (through the store's own reference) the storage alive, so a closed
// estate frees its store. An ObjectIdentifier can only be reused by a new
// storage after the old storage is freed, and the old storage is only freed
// after its store is, so a live weak reference always belongs to the storage
// with that identifier. Dead entries are swept on every call, which bounds
// the map by the number of live stores.
//
// Sidecar comparison: two sidecar URLs name the same sidecar when their
// lexically normalised absolute paths are equal (`sidecarIdentity`). The Rust
// port applies the same rule, so the two ports accept and refuse the same
// pairs. Foundation's `standardizedFileURL` is not used: its standardisation
// is not documented as purely lexical, and the rule has to be one the Rust
// port reproduces exactly without touching the filesystem.

import Foundation
import PersistenceKit
import Synchronization

/// One registry entry: the store, held weakly, and the sidecar it was opened
/// with, which a later opener's sidecar is compared against through
/// `sidecarIdentity`.
private struct SharedStoreEntry: Sendable {
    weak var store: VectorStore?
    let sidecarURL: URL?
}

/// The identity of a sidecar for the registry's comparison: the absolute path
/// (a relative file URL resolves against the current directory), with `.`
/// components dropped and each `..` removing the component before it (a `..`
/// at the root stays at the root). Purely lexical: symlinks are not resolved
/// and the filesystem is not read. A trailing `/` and repeated `/` do not
/// change the identity. Twin: `sidecar_identity` in
/// rust/src/vector_store/shared_registry.rs.
private func sidecarIdentity(_ url: URL?) -> String? {
    guard let url else { return nil }
    var components: [Substring] = []
    for component in url.absoluteURL.path.split(separator: "/", omittingEmptySubsequences: true) {
        switch component {
        case ".":
            continue
        case "..":
            if !components.isEmpty { components.removeLast() }
        default:
            components.append(component)
        }
    }
    return "/" + components.joined(separator: "/")
}

/// Process-wide map from storage identity to its store. The mutex is held
/// across the look-up-or-create, so concurrent openers on one storage
/// construct exactly one store.
private let sharedStoreRegistry = Mutex<[ObjectIdentifier: SharedStoreEntry]>([:])

extension VectorStore {

    /// The one VectorStore for `storage`: the same instance for every caller
    /// holding the same storage object, and a new default-configured one the
    /// first time, or after the previous store for that storage has been
    /// released. This is the only public path to a store; the initializer is
    /// internal, reachable from tests through `@testable import SynapseKit`.
    ///
    /// The registry holds the store weakly: it stays alive only as long as a
    /// caller holds the returned reference.
    ///
    /// - Parameters:
    ///   - storage: The PersistenceKit storage instance. Must be a reference
    ///     type (a class or actor), since the store is keyed on its identity;
    ///     the conformer must keep one instance per estate for the store to
    ///     be one per estate.
    ///   - sidecarURL: Optional `.vec` sidecar: the resident array is loaded
    ///     from it on first use and kept in sync on every write.
    /// - Throws: `SynapseKitError.storeConfigurationMismatch` when the storage
    ///   already has a live store opened with a different sidecar. Two sidecar
    ///   URLs are the same sidecar when their lexically normalised absolute
    ///   paths are equal (`/x/./y` and `/x/y` are one sidecar). A
    ///   storage has one store and a store has one sidecar, so the second
    ///   opener is refused rather than handed a store configured differently
    ///   from what it asked for.
    public static func shared(
        for storage: any Storage & AnyObject,
        sidecarURL: URL? = nil
    ) throws -> VectorStore {
        let key = ObjectIdentifier(storage)
        return try sharedStoreRegistry.withLock { registry in
            registry = registry.filter { $0.value.store != nil }
            if let entry = registry[key], let store = entry.store {
                guard sidecarIdentity(entry.sidecarURL) == sidecarIdentity(sidecarURL) else {
                    throw SynapseKitError.storeConfigurationMismatch(
                        "the store for this storage was opened with sidecar "
                        + "\(entry.sidecarURL?.path ?? "none"); this opener asked for "
                        + "\(sidecarURL?.path ?? "none")")
                }
                return store
            }
            let store = VectorStore(storage: storage, sidecarURL: sidecarURL)
            registry[key] = SharedStoreEntry(store: store, sidecarURL: sidecarURL)
            return store
        }
    }

    /// Number of entries in the registry after sweeping the dead ones. Lets
    /// the tests check the registry does not grow with released stores.
    static func sharedRegistryEntryCount() -> Int {
        sharedStoreRegistry.withLock { registry in
            registry = registry.filter { $0.value.store != nil }
            return registry.count
        }
    }
}
