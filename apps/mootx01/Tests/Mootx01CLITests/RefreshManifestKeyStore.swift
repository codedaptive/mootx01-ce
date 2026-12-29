// RefreshManifestKeyStore.swift
//
// UpgradeRefreshManifestKeyOrderTests' stub Keychain, and the failures its stubs throw.

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

/// A stub Keychain keyed by estate path. It records the manifest's encryption on
/// disk at each provide call (nil when there is no readable manifest), so the
/// order of key and manifest is observable. With `refuses`, every call throws and
/// no key is held.
final class RefreshManifestKeyStore: @unchecked Sendable {
    private let lock = NSLock()
    private let refuses: Bool
    private var keys: [String: Data] = [:]
    private var manifestsAtCall: [EstateManifest.Encryption?] = []
    private var mints = 0

    init(refuses: Bool = false) {
        self.refuses = refuses
    }

    /// The manifest's encryption on disk at each provide call, in call order.
    var manifestsAtProvision: [EstateManifest.Encryption?] { lock.withLock { manifestsAtCall } }
    var provisionCount: Int { lock.withLock { manifestsAtCall.count } }
    var mintCount: Int { lock.withLock { mints } }

    /// Mint once per path, then load the same bytes on every later call.
    func provide(_ record: EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin) {
        let onDisk = Self.manifestEncryption(on: record)
        lock.withLock { manifestsAtCall.append(onDisk) }
        if refuses { throw RefreshManifestStubFailure.provisionRefused }
        return lock.withLock { () -> (key: Data, origin: EstateOpenPosture.KeyOrigin) in
            if let existing = keys[record.directory.path] {
                return (key: existing, origin: .existing)
            }
            let key = Data(repeating: 0x2A, count: 32)
            keys[record.directory.path] = key
            mints += 1
            return (key: key, origin: .minted)
        }
    }

    /// Hold a key for this estate, as an earlier install would have minted it.
    func seed(_ key: Data, for record: EstateRecord) {
        lock.withLock { keys[record.directory.path] = key }
    }

    /// The key still held for this estate, without providing or minting one.
    func storedKey(for record: EstateRecord) -> Data? {
        lock.withLock { keys[record.directory.path] }
    }

    /// The manifest's encryption on disk, nil when there is no manifest or it cannot be read.
    private static func manifestEncryption(on record: EstateRecord) -> EstateManifest.Encryption? {
        guard FileManager.default.fileExists(atPath: record.manifestURL.path) else { return nil }
        return try? EstateCatalog.readManifest(of: record).encryption
    }
}

/// The failures the refusing stub provider and the refusing stub remover throw.
enum RefreshManifestStubFailure: Error, CustomStringConvertible {
    case provisionRefused
    case removalRefused

    var description: String {
        switch self {
        case .provisionRefused: return "key provision refused"
        case .removalRefused: return "manifest removal refused"
        }
    }
}

#endif
