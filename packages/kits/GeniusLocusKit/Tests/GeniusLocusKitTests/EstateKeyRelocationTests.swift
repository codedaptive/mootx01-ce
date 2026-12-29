// EstateKeyRelocationTests.swift
// Key relocation follows the estate file, with isolated in-memory custody.

import Foundation
import LocusKitEstateFixture
import MootProductIdentity
import PersistenceKit
import Testing
@testable import GeniusLocusKit
#if canImport(Security)
import Security
import PersistenceKitSQLite
#endif
#if os(macOS) && canImport(LocalAuthentication)
import LocalAuthentication
#endif
import EstateEncryption   // the R-93 guard's MigrationError, and the harness key file the table's harness rows write

#if os(macOS) && canImport(Security) && canImport(LocalAuthentication)
/// Key relocation follows the file using isolated in-memory custody (S-324, R-326).
@Suite("EstateOpenPosture — key relocation", .serialized, .scratchDirectory)
struct EstateKeyRelocationTests {

    @Test("relocateKey moves the item to the new path's account once, then reports nothing to move")
    func relocationMovesTheKeyOnce() throws {
        let custody = InMemoryEstateKeyCustody()
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let base = TestScratch.directory
            .appendingPathComponent("estate-key-relocation-\(UUID().uuidString)", isDirectory: true)
        let old = base.appendingPathComponent("flat/estate.sqlite")
        let new = base.appendingPathComponent("databases/default/estate.sqlite")
        // No key anywhere: nothing to move, nothing minted.
        #expect(try EstateOpenPosture.relocateKey(from: old, to: new, custody: custody) == false)
        let key = try EstateOpenPosture.provideKey(databaseURL: old, manifest: nil, custody: custody)
        #expect(try EstateOpenPosture.relocateKey(from: old, to: new, custody: custody) == true)
        #expect(try EstateOpenPosture.existingKey(databaseURL: new, custody: custody) == key, "the same key bytes follow the file")
        #expect(throws: EstateOpenPosture.Error.self) { try EstateOpenPosture.existingKey(databaseURL: old, custody: custody) }
        // Second call: already at the new path.
        #expect(try EstateOpenPosture.relocateKey(from: old, to: new, custody: custody) == false)
        #expect(try EstateOpenPosture.existingKey(databaseURL: new, custody: custody) == key)
    }

    @Test("A key already at the new path decides the relocation and is never changed", arguments: [
        (name: "differentKey", oldKey: Optional(Data(repeating: 0x41, count: 32)),
         newKey: Data(repeating: 0x42, count: 32), unreadable: false, destinationDatabase: false, conflict: true),
        (name: "equalKey", oldKey: Optional(Data(repeating: 0x41, count: 32)),
         newKey: Data(repeating: 0x41, count: 32), unreadable: false, destinationDatabase: false, conflict: false),
        (name: "plaintextWithDestinationDatabase", oldKey: Optional<Data>.none,
         newKey: Data(repeating: 0x42, count: 32), unreadable: false, destinationDatabase: true, conflict: true),
        (name: "plaintextWithoutDestinationDatabase", oldKey: Optional<Data>.none,
         newKey: Data(repeating: 0x42, count: 32), unreadable: false, destinationDatabase: false, conflict: false),
        (name: "unreadableDestinationKey", oldKey: Optional<Data>.none,
         newKey: Data(repeating: 0x42, count: 32), unreadable: true, destinationDatabase: false, conflict: true),
    ])
    func destinationKeyDecidesRelocation(
        name: String, oldKey: Data?, newKey: Data, unreadable: Bool, destinationDatabase: Bool, conflict: Bool
    ) throws {
        let stored = InMemoryEstateKeyCustody()
        let base = TestScratch.directory
            .appendingPathComponent("estate-key-relocation-\(UUID().uuidString)", isDirectory: true)
        let old = base.appendingPathComponent("a/estate.sqlite")
        let new = base.appendingPathComponent("b/estate.sqlite")
        let oldAccount = KeychainKeyStore.estateAccount(for: old)
        let newAccount = KeychainKeyStore.estateAccount(for: new)
        if let oldKey { try stored.storeKey(oldKey, account: oldAccount, accessGroup: nil) }
        try stored.storeKey(newKey, account: newAccount, accessGroup: nil)
        let custody: any GLKEstateKeyCustody = unreadable
            ? UnreadableEstateKeyCustody(backing: stored, unreadableAccount: newAccount)
            : stored
        if destinationDatabase {
            try FileManager.default.createDirectory(at: new.deletingLastPathComponent(), withIntermediateDirectories: true)
            try Data("destination estate".utf8).write(to: new)
        }

        if conflict {
            let error = #expect(throws: EstateOpenPosture.Error.self) {
                try EstateOpenPosture.relocateKey(from: old, to: new, custody: custody)
            }
            if case .keyConflict(let destination)? = error {
                #expect(destination == new)
            } else {
                Issue.record("\(name): expected keyConflict, got \(String(describing: error))")
            }
        } else {
            #expect(try EstateOpenPosture.relocateKey(from: old, to: new, custody: custody) == false)
        }
        #expect(try stored.probeExistingKey(account: oldAccount, accessGroup: nil) == oldKey)
        #expect(try stored.probeExistingKey(account: newAccount, accessGroup: nil) == newKey)
    }
}
#endif
