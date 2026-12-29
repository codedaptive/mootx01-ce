// InstallStaleDeclarationKeyOrderTests+Fixtures.swift
//
// The fixed `now`, the stub Keychain, the stub failures and the scratch catalog
// shared by the install stale declaration key order suite's files.

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

/// A stub Keychain keyed by estate path, recording the manifest at provision time.
final class StaleDeclarationKeyStore: @unchecked Sendable {
    struct Provision: Equatable, Sendable {
        let encryption: EstateManifest.Encryption?
        let key: Data
        let origin: EstateOpenPosture.KeyOrigin
    }

    private let lock = NSLock()
    private var keys: [String: Data] = [:]
    private var provisions: [Provision] = []
    private var mints = 0

    var provisionCalls: [Provision] { lock.withLock { provisions } }
    var mintCount: Int { lock.withLock { mints } }

    /// Mint once per path, then load the same bytes on every retry.
    func provide(_ record: EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin) {
        let encryption = try Self.declaration(of: record)
        return lock.withLock {
            let key: Data
            let origin: EstateOpenPosture.KeyOrigin
            if let existing = keys[record.directory.path] {
                key = existing
                origin = .existing
            } else {
                key = Data(repeating: 0x2A, count: 32)
                keys[record.directory.path] = key
                mints += 1
                origin = .minted
            }
            provisions.append(Provision(encryption: encryption, key: key, origin: origin))
            return (key: key, origin: origin)
        }
    }

    /// `provide` behind GLK's guard: refused while `estate.json` declares plaintext for a file that is not ciphertext.
    func provideUnlessPlaintextDeclared(_ record: EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin) {
        if try Self.declaration(of: record) == .plaintext,
           EstateOpenPosture.fileState(at: record.databaseURL) != .ciphertext {
            throw EstateOpenPosture.Error.plaintextDeclared(databaseURL: record.databaseURL)
        }
        return try provide(record)
    }

    private static func declaration(of record: EstateRecord) throws -> EstateManifest.Encryption? {
        guard let bytes = try? Data(contentsOf: record.manifestURL), !bytes.isEmpty else { return nil }
        return try EstateCatalog.readManifest(of: record).encryption
    }

    /// The key still held for this estate, without providing or minting one.
    func storedKey(for record: EstateRecord) -> Data? {
        lock.withLock { keys[record.directory.path] }
    }
}

enum StaleDeclarationStubFailure: Error, Equatable, CustomStringConvertible {
    case provision
    case manifest
    case removal

    var description: String {
        switch self {
        case .provision: return "key provision refused"
        case .manifest: return "manifest write refused"
        case .removal: return "manifest removal refused"
        }
    }
}

extension DrainClosesEstateTests.InstallStaleDeclarationKeyOrderTests {
    static let now = Date(timeIntervalSince1970: 1_790_000_000)

    struct Scratch {
        let root: URL
        let previousOverride: URL?
        let record: EstateRecord

        init(kind: EstateRecordKind = .registered) throws {
            let root = FileManager.default.temporaryDirectory
                .appendingPathComponent("mootx01-install-key-order-\(UUID().uuidString)", isDirectory: true)
            let previous = EstateCatalog.configurationDirectoryOverride
            do {
                let configuration = root.appendingPathComponent("config", isDirectory: true)
                try FileManager.default.createDirectory(at: configuration, withIntermediateDirectories: true)
                EstateCatalog.configurationDirectoryOverride = configuration
                try #require(EstateCatalog.catalogURL.path.hasPrefix(root.path + "/"),
                             "the catalog must be the scratch one before creation")
                let catalog = try EstateCatalog.create()
                let record = EstateRecord(name: catalog.active.name, directory: catalog.active.directory, kind: kind)
                try #require(record.directory.path.hasPrefix(root.path + "/"),
                             "the manifest must stay under the scratch catalog")
                try EstateCatalog.writeManifest(
                    EstateManifest(name: record.name, schemaVersion: GeniusLocusKitSchema.version,
                                   formatVersion: .v1_18, encryption: .plaintext,
                                   created: ISO8601DateFormatter().string(from: DrainClosesEstateTests.InstallStaleDeclarationKeyOrderTests.now)),
                    to: record)
                self.root = root
                previousOverride = previous
                self.record = record
            } catch {
                EstateCatalog.configurationDirectoryOverride = previous
                try? FileManager.default.removeItem(at: root)
                throw error
            }
        }

        var catalogIsScratch: Bool { EstateCatalog.catalogURL.path.hasPrefix(root.path + "/") }

        /// Restore the process-wide redirect even when a test throws.
        func tearDown() {
            EstateCatalog.configurationDirectoryOverride = previousOverride
            try? FileManager.default.removeItem(at: root)
        }
    }
}
#endif
