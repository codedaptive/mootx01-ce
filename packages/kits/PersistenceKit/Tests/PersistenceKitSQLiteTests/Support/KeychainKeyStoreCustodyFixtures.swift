// KeychainKeyStoreCustodyFixtures.swift
// KeychainKeyStoreCustodyTests setup: key directories, estate file bytes, the pinned refusal and the refusal checks.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitSQLiteTestSupport

#if DEBUG

extension KeychainKeyStoreCustodyTests {

    // MARK: - Helpers

    /// A directory path inside the case's scratch directory that no test has
    /// created: `url(_:)` only names the path. Each call is unique, so parallel
    /// tests never share a key directory.
    func uniqueDirectoryURL() -> URL {
        PersistenceScratchDirectory.url("keychain-custody")
    }

    /// Creates an empty per-test key directory inside the case's scratch
    /// directory and returns its URL.
    func makeKeyDirectory() throws -> URL {
        try PersistenceScratchDirectory.directory("keychain-custody")
    }

    /// Writes `data` as `name` inside `dir`.
    func write(_ data: Data, named name: String, in dir: URL) throws {
        try data.write(to: dir.appendingPathComponent(name))
    }

    /// The manifest the scan reads as an encrypted estate: top-level
    /// `encryption` is the string "encrypted".
    var encryptedManifest: Data {
        Data(#"{"encryption":"encrypted"}"#.utf8)
    }

    /// A 4096-byte file whose first 16 bytes are not the SQLite magic. The scan
    /// classifies it as ciphertext, the same as a SQLCipher page 1.
    func ciphertextDatabase() -> Data {
        Data(repeating: 0xA5, count: 4096)
    }

    /// A 4096-byte plaintext SQLite file: the 16-byte magic "SQLite format 3\0",
    /// then zeros. The scan reads its header as plaintext and does not block.
    func plaintextDatabase() -> Data {
        var bytes = Array("SQLite format 3".utf8)
        bytes.append(0x00)
        bytes += [UInt8](repeating: 0x00, count: 4096 - bytes.count)
        return Data(bytes)
    }

    /// The refusal text for an encrypted `estate` found in `directory`, with the
    /// Keychain service and account taken from `store`. Pinned in full.
    func refusal(_ store: InMemoryDatabaseKeyStore, estate: String, in directory: URL) -> String {
        "the estate key (Keychain service \(store.service), account \(store.account)) is not in the Keychain, "
            + "and \(estate) in \(directory.path) is an encrypted estate. "
            + "MOOTx01 will not make a new key: a new key cannot open estates encrypted with the old one. "
            + "Nothing was written. Restore the Keychain item from your own backup (or a Keychain backup of this Mac), then start again."
    }

    /// The reason carried by the `backendUnavailable` error that `mint` throws.
    /// Returns nil when `mint` returns a key, or throws some other error, and
    /// records that as an issue.
    func backendUnavailableReason(_ mint: () throws -> Data) -> String? {
        do {
            _ = try mint()
            Issue.record("the mint returned a key where a refusal was required")
            return nil
        } catch StorageError.backendUnavailable(let reason) {
            return reason
        } catch {
            Issue.record("expected StorageError.backendUnavailable, got \(error)")
            return nil
        }
    }

    /// Asserts that no item exists for the store's account: `loadKey()`
    /// throws `backendUnavailable` carrying the missing-key fix-it, not a key.
    func expectNoKeyWasMinted(_ store: InMemoryDatabaseKeyStore) {
        do {
            _ = try store.loadKey()
            Issue.record("loadKey() returned a key after a refused mint; no Keychain item may exist")
        } catch StorageError.backendUnavailable(let reason) {
            #expect(reason.contains("will not make a new key"), "loadKey() after a refusal: \(reason)")
        } catch {
            Issue.record("loadKey() after a refusal threw \(error), expected backendUnavailable")
        }
    }

    /// Restores owner access and removes the test's key directory, including
    /// a directory a test made unreadable. A missing directory is not an error.
    func cleanUp(_ dir: URL, service _: String) {
        try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: dir.path)
        try? FileManager.default.removeItem(at: dir)
    }
}
#endif
