// EstateAdmin+Init.swift
//
// The public EstateAdmin initializer, with the durable key-material lifetime.

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory

extension EstateAdmin {
    /// Create an admin engine.
    ///
    /// - Parameters:
    ///   - estatesDirectory: Filesystem directory for SQLite-backed
    ///     estate stores. Created on demand at provision time. InMemory estates
    ///     do not touch it.
    ///   - cacheConfig: Per-estate cache configuration applied to every estate
    ///     this engine provisions. Defaults to `Self.resolveCacheConfig()`,
    ///     which reads the environment and otherwise returns the cache-ON
    ///     default. Tests pass an explicit value (e.g. `.disabled`) to pin
    ///     behaviour.
    ///   - postureSource: Where a new SQLite estate's posture comes from. The
    ///     production host passes `.defaultEstate`. There is no default value, so
    ///     a caller always chooses.
    ///   - keychainService: Keychain service of the estates directory's key item.
    ///     The production host passes `MootProductIdentity.Keychain.estateKeyService`.
    public init(
        estatesDirectory: URL,
        cacheConfig: EstateCacheConfig = EstateAdmin.resolveCacheConfig(),
        postureSource: NewEstatePostureSource,
        keychainService: String
    ) {
        self.init(
            estatesDirectory: estatesDirectory,
            cacheConfig: cacheConfig,
            postureSource: postureSource,
            keychainService: keychainService,
            lifetime: .durable
        )
    }
}
