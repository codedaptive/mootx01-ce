// DbCreateCommand+performCreate.swift
//
// The `db create` sequence `DbCreateCommand.run` calls, and tests call with stub
// key providers on a scratch catalog.

import Foundation
import GeniusLocusKit

extension DbCreateCommand {
    /// The create sequence used by `run` and by tests with stub key providers on
    /// a scratch catalog. Registered names and paths are refused before the directory
    /// check or any create effect. Order on the encrypted path: directory, key,
    /// manifest, registration. A nil `provideKey` means this platform has no Keychain, so
    /// no key is minted and the manifest still records the posture.
    /// A failed create with origin `.minted` guards the estate directory, removes
    /// its entries, re-lists it immediately before disposing the key, then removes
    /// the empty directory. A remaining entry or non-ENOENT re-list failure refuses
    /// disposal, keeping the key, directory and remaining files. A disposal failure keeps
    /// the emptied directory. A key with any other origin may protect an estate's
    /// data on disk, so cleanup removes the directory without disposing any key.
    /// A provider that throws reports no origin, so nothing is disposed. Directory
    /// refusal, removal or re-list failure, and disposer errors are reported as
    /// incomplete cleanup, never as "Nothing was created".
    ///
    /// - Parameters:
    ///   - writeManifest: Writes the manifest after the key's origin is recorded.
    ///     Defaults to the catalog writer; tests can inject a write failure.
    ///   - removeDirectory: Removes the whole estate directory during non-minted
    ///     cleanup, without disposing any key. Defaults to FileManager removal;
    ///     tests can inject a removal failure.
    ///   - removeEntry: Removes each entry during minted-key cleanup, after the
    ///     directory guard and before key disposal. Defaults to FileManager removal,
    ///     which unlinks symbolic links and recursively removes subdirectories;
    ///     tests can inject an entry-removal failure.
    static func performCreate(
        value: String, noEncrypt: Bool, now: Date,
        provideKey: ((EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))?,
        disposeKey: (URL) -> [any Error],
        catalog: inout EstateCatalog,
        writeManifest: (EstateManifest, EstateRecord) throws -> Void = { try EstateCatalog.writeManifest($0, to: $1) },
        removeDirectory: (URL) throws -> Void = { try FileManager.default.removeItem(at: $0) },
        removeEntry: (URL) throws -> Void = { try FileManager.default.removeItem(at: $0) }
    ) throws -> Created {
        if let existing = try catalog.registeredRecord(selecting: value) {
            throw DbRefusal("an estate named '\(existing.name)' is already registered")
        }
        let selector = try EstateCatalog.EstateSelector(value)
        let registered = selector.path == nil
        let directory = selector.directory ?? catalog.directory(forBareName: selector.name)
        let record = EstateRecord(name: selector.name, directory: directory,
                                  kind: registered ? .registered : .transient)

        if registered, catalog.record(named: selector.name) != nil {
            throw DbRefusal("an estate named '\(selector.name)' is already registered")
        }
        // Only a registered estate, owned by this machine, may be encrypted with
        // a Keychain-held key. An unregistered estate is plaintext by definition.
        if !registered, !noEncrypt {
            throw DbRefusal(
                "'\(record.directory.path)' would be an unregistered estate, and only a registered estate can be encrypted. Pass --no-encrypt, or create it by name and register it.")
        }
        do {
            try EstateCatalog.refuseInsideInstallTree(record.directory)
        } catch {
            throw DbRefusal(String(describing: error))
        }
        if FileManager.default.fileExists(atPath: record.directory.path) {
            throw DbRefusal("'\(record.directory.path)' already exists; delete it or choose another name")
        }

        // The directory is the estate's identity on disk; the substrate writes the
        // SQLite file lazily on first open. On the encrypted path the key is provided
        // next, and only then does the manifest name the estate encrypted: the
        // manifest records the posture, so it must never describe an estate whose
        // key does not exist.
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        let encrypted = !noEncrypt
        // Set only when the provider reports origin `.minted`, so only a key this
        // create made can be disposed on failure. Any other origin (`.existing`,
        // `.recreatedFromBackup`, `.restoredFromBackup`) may belong to an estate whose
        // data is still on disk. A provider that throws reports no origin, so this
        // stays false and nothing is disposed. Plaintext never asks for a key and
        // never disposes.
        var mintedKey = false
        /// Undo the failed create, re-listing before minted-key disposal. A remaining
        /// entry or non-ENOENT re-list failure keeps the key and directory and is appended to
        /// the incomplete-cleanup failures; disposal must succeed before rmdir.
        func failClosed(_ error: any Error) -> DbFailure {
            var cleanupFailures: [any Error] = []
            do {
                if mintedKey {
                    try refuseUnlessEstateDirectory(record.directory)
                    try removeEstateEntries(record.directory, removeEntry: removeEntry)
                    try refuseUnlessKeyDirectoryIsEmpty(record)
                    cleanupFailures = disposeKey(record.databaseURL)
                    if cleanupFailures.isEmpty {
                        try removeEmptyEstateDirectory(record.directory)
                    }
                } else {
                    try removeDirectory(record.directory)
                }
            } catch {
                cleanupFailures.append(error)
            }
            let message = "could not prepare estate '\(record.name)': \(error)."
            if !cleanupFailures.isEmpty {
                let remaining = cleanupFailures.map { String(describing: $0) }.joined(separator: "; ")
                return DbFailure("\(message) Cleanup did not finish: \(remaining)")
            }
            return DbFailure("\(message) Nothing was created. Use --no-encrypt to create an unencrypted estate.")
        }

        // The key comes first: a failure here leaves only the empty directory to undo.
        if encrypted, let provideKey {
            do {
                let provided = try provideKey(record)
                mintedKey = provided.origin == .minted
            } catch { throw failClosed(error) }
        }
        let manifest = EstateManifest(
            name: record.name,
            schemaVersion: GeniusLocusKitSchema.version,
            formatVersion: .current,
            encryption: encrypted ? .encrypted : .plaintext,
            created: ISO8601DateFormatter().string(from: now))
        do {
            try writeManifest(manifest, record)
        } catch {
            throw failClosed(error)
        }
        if registered {
            do { try catalog.register(name: record.name, directory: record.directory) } catch { throw failClosed(error) }
        }
        return Created(record: record, registered: registered)
    }
}
