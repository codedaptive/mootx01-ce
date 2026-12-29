// CommunityEstateHost+OpenEstate.swift
// EstateLifecycleAuthority.openEstate(): the one open of the catalog record through GeniusLocusKit (CORE-01: fail closed).

import MootFactExtractorActivation
import Foundation
import MootProductIdentity
import OSLog
import MootDaemonProvider
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.EstateHost")

extension CommunityEstateHost {

    // MARK: - EstateLifecycleAuthority

    /// Open (or create on a fresh record) the estate and return its identity proof.
    public func openEstate() async throws -> EstateReadyProof {
        if let proof = cachedProof { return proof }
        if let opening { return try await opening.value }
        let task = Task { try await self.performOpen() }
        opening = task
        defer { opening = nil }
        return try await task.value
    }

    private func performOpen() async throws -> EstateReadyProof {
        if let directory = legacyApplicationSupportDirectory,
           record.kind == .registered, record.name == EstateCatalog.defaultName {
            let legacyURL = AppContainerLayoutMigration.legacyDatabaseURL(applicationSupportDirectory: directory)
            _ = try EstateOpenPosture.requireLegacyPosture(
                declared: try EstateManifestRefresh.declaredEncryption(record) ?? .encrypted,
                databaseURL: legacyURL, custody: KeychainEstateKeyCustody())
            if AppContainerLayoutMigration.pending(applicationSupportDirectory: directory, record: record) {
                throw CommunityAppEstatePending(legacyDatabaseURL: legacyURL)
            }
        }
        try legacyAppEstateReadiness?.requireBeforeCreatingCanonical(at: record.databaseURL)
        let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: record)
        if let declaration = resolved.declaration {
            _ = try EstateOpenPosture.requireRequestedPosture(
                declared: declaration, for: record, custody: KeychainEstateKeyCustody())
        }
        let isFirstRun = !databaseExists
        if isFirstRun {
            try FileManager.default.createDirectory(
                at: record.databaseURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        }
        let newDatabase = try EstateDatabaseClassifier.sqliteFile(at: record.databaseURL)
        if isFirstRun && newDatabase == nil {
            throw CommunityFirstRunDatabaseNotNew(database: record.databaseURL.path)
        }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0),
            encryptionConfig: resolved.encryption
        ))
        let owner = OwnerCredentials(ownerIdentifier: ownerIdentifier)

        // Open through the kit. A fresh record is created first, as serve
        //    does; an existing file is opened, never re-initialised. The
        //    identity store follows the record kind; the daemon's estate
        //    federates.
        let keyStore: (any EstateIdentityKeyStore)? = identityKeyStore
            ?? (record.kind == .registered ? nil : InMemoryEstateIdentityKeyStore())
        await ProductRuntimeAccounting.install(on: kit)
        await EncoderSettings.install(on: kit, settingsDirectory: EncoderSettings.settingsDirectory(of: record))
        await kit.setModelDirectoryResolver(
            BundledModelDirectoryResolver(dataDirectory: EstateCatalog.configurationDirectory))
        // The clock is read once here: a first run's create, the open and the
        // post-open sequence below are stamped with the same instant.
        let now = Date()
        if isFirstRun {
            _ = try await Estate.create(storage: storage, owner: owner, now: now)
        }
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: keyStore, federate: true, now: now)
        // The recall settings are rows of the estate's preferences table, read
        // once it is open.
        await RecallSettingsHost.install(on: kit, handle: handle)
        if isFirstRun {
            try await kit.provisionDefaultEncoderIfAbsent(for: handle)
        }
        if let newDatabase {
            _ = try await GLKMigrationCatalog.createCurrentLayout(
                kit: kit, handle: handle, newDatabase: newDatabase, now: now)
            try EstateManifestRefresh.refreshCurrent(
                estate: record, encryption: EstateOpenPosture.declaredEncryption(for: resolved.encryption),
                declaration: resolved.declaration, admission: nil, now: now)
        } else {
            _ = try await prepareExisting(handle: handle, now: now)
        }
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
        try await kit.rebuildDerivedAccelerators(for: handle, now: now)

        // The proof: the estate's UUID and the highest migration version
        //    applied across the kits sharing this storage.
        let version = try await storage.currentSchemaVersion()
        guard version >= 0 else { throw CommunityDaemonError.unexpectedSchemaVersion(version) }
        let proof = EstateReadyProof(estateIdentifier: handle.estateUUID, schemaVersion: UInt64(version))

        openHandle = handle
        openStorage = storage
        cachedProof = proof
        log.debug("estate opened: record=\(self.record.name, privacy: .public) uuid=\(proof.estateIdentifier) schema=\(proof.schemaVersion)")
        return proof
    }
}
