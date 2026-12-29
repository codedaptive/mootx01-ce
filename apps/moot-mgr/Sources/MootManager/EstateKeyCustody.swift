// EstateKeyCustody.swift
//
// Custody of the estates directory's one key: the Keychain account, the store
// factory, and the text of a key-store error.

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory

// MARK: - Estates directory key custody

/// Custody of the estates directory's one key. Swift keeps it in the Keychain
/// (`KeychainKeyStore`), under one account derived from the estates directory's
/// path with symbolic links resolved (`keyDirectory`), with no shared access group.
/// The rules live here once, for the admin engine's creates and the host's start:
///
/// - Encrypted posture loads the key, or mints it when the Keychain holds none
///   and the directory holds no encrypted estate (R-78).
/// - An unreadable item is never replaced, and a minted key never lands beside
///   an encrypted estate.
///
/// A Keychain add is atomic, and a duplicate add adopts the existing item, so a
/// refused Swift create or start never leaves a key behind. Swift has no case like
/// the Rust port's, whose custody writes (the key file and the backup record) are
/// not atomic and can leave a key file (MOOT_MGR_SPEC §16).
struct EstateKeyCustody: Sendable {
    /// Builds custody over the resolved account directory; nil means no Keychain.
    typealias KeyStoreFactory = @Sendable (_ service: String, _ keyDirectory: URL) -> (any DatabaseKeyStore)?

    /// Production uses the Keychain; tests inject an in-memory store (R-326, S-350).
    static let keychainStore: KeyStoreFactory = { service, keyDirectory in
        #if canImport(Security)
        return KeychainKeyStore(service: service, estateURL: keyDirectory)
        #else
        return nil
        #endif
    }

    /// The store factory shared by the admin engine and the host start.
    let makeStore: KeyStoreFactory

    /// Keychain service the estates directory's key item lives under.
    let service: String
    let directory: URL
    /// The estates directory with symbolic links resolved (`keyDirectory(for:)`).
    /// It names the Keychain account and is the directory the R-78 scan reads, so
    /// every spelling of one directory (a link to it, `/var` or `/private/var`)
    /// reaches the same key item.
    let keyDirectory: URL

    /// Custody of `directory`'s key under the Keychain `service`. The account
    /// directory is resolved here, once, for both the admin engine and the host start.
    /// Tests pass an in-memory store factory so no test reaches a Keychain (R-326, S-350).
    init(service: String, directory: URL, makeStore: @escaping KeyStoreFactory = EstateKeyCustody.keychainStore) {
        self.service = service
        self.directory = directory
        self.keyDirectory = Self.keyDirectory(for: directory)
        self.makeStore = makeStore
    }

    /// The directory the Keychain account is derived from: `directory` standardized,
    /// with every symbolic link in it resolved.
    ///
    /// Foundation's `resolvingSymlinksInPath()` leaves a path that does not exist
    /// unresolved, and the estates directory does not exist until the first SQLite
    /// create makes it, while the key may be minted at the start before that. So the
    /// deepest ancestor that exists is resolved and the missing components are put
    /// back after it. The answer is the same before and after the directory is made:
    /// were only existing paths resolved, a directory reached through a link would
    /// name one account at its first start and another once it exists, and the key
    /// minted under the first would never be found again.
    ///
    /// Foundation also drops a leading `/private` from a resolved path that exists, so
    /// `/var/...` and `/private/var/...` give the same answer.
    static func keyDirectory(for directory: URL) -> URL {
        var existing = directory.standardizedFileURL
        var missing: [String] = []
        while !FileManager.default.fileExists(atPath: existing.path), existing.path != "/" {
            missing.insert(existing.lastPathComponent, at: 0)
            existing = existing.deletingLastPathComponent()
        }
        var resolved = existing.resolvingSymlinksInPath()
        for component in missing {
            resolved.appendPathComponent(component, isDirectory: true)
        }
        return resolved.standardizedFileURL
    }

    /// The text for an error the key store threw: the store's own reason, without
    /// the enum case name around it.
    static func reason(of error: Error) -> String {
        guard let storage = error as? StorageError else { return String(describing: error) }
        switch storage {
        case .backendUnavailable(let reason): return reason
        case .backendError(let underlying): return underlying
        default: return storage.description
        }
    }
}
